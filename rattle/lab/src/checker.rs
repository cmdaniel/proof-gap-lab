//! The "trusted kernel": translate DSL programs into AnTT, the proof assistant
//! in which Rattle's contracts and proofs are written. The counterpart of
//! `to_z3` in the other editions.
//!
//! For each program this writes three kinds of AnTT text:
//!
//!   reference  the program's semantics as AnTT definitions over Rattle's
//!              mathematical integers, and its input domain
//!   promise    one theorem per promise: for every input in the domain, the
//!              outputs of `reference` keep the promise
//!   contract   the `requires` / `ensures` that the compiled function must
//!              meet: it computes exactly `reference`
//!
//! Every subterm is parenthesised, so this translation has no precedence
//! table to get wrong. It is trusted, like `to_z3`: a proof is about the
//! program as translated here.

use crate::dsl::{CmpOp, Expr, Program};

/// The AnTT name of a DSL name. AnTT names may hold `_`, so they are kept.
fn name(n: &str) -> String {
    n.to_string()
}

/// `pos 25` or `negsuc 4` (that is -5).
fn int_literal(v: i64) -> String {
    if v >= 0 {
        format!("(pos {v})")
    } else {
        format!("(negsuc {})", -(v + 1))
    }
}

struct Translator<'a> {
    prog: &'a Program,
}

impl<'a> Translator<'a> {
    fn args(&self) -> String {
        self.prog.input_names().join(" ")
    }

    fn is_input(&self, n: &str) -> bool {
        self.prog.inputs.iter().any(|(m, _)| m == n)
    }

    /// The definition that a let or an output names.
    fn defined(&self, n: &str) -> Option<&'a Expr> {
        self.prog
            .lets
            .iter()
            .chain(self.prog.outputs.iter())
            .find(|(m, _)| m == n)
            .map(|(_, e)| e)
    }

    fn is_bool(&self, e: &Expr) -> bool {
        match e {
            Expr::BoolConst(_)
            | Expr::Cmp(..)
            | Expr::And(_)
            | Expr::Or(_)
            | Expr::Not(_)
            | Expr::Implies(..) => true,
            Expr::If(_, t, _) => self.is_bool(t),
            Expr::Var(n) => match self.defined(n) {
                Some(d) => self.is_bool(d),
                None => false,
            },
            _ => false,
        }
    }

    fn var(&self, n: &str) -> String {
        if self.is_input(n) { name(n) } else { format!("({} {})", name(n), self.args()) }
    }

    /// An integer or Boolean term, for definitions.
    fn term(&self, e: &Expr) -> String {
        let t = |x: &Expr| self.term(x);
        match e {
            Expr::Var(n) => self.var(n),
            Expr::Const(v) => int_literal(*v),
            Expr::BoolConst(b) => (if *b { "true" } else { "false" }).to_string(),
            Expr::Add(a, b) => format!("({} +ℤ {})", t(a), t(b)),
            Expr::Sub(a, b) => format!("({} -ℤ {})", t(a), t(b)),
            Expr::Mul(a, b) => format!("({} *ℤ {})", t(a), t(b)),
            // `floor_div` rounds down, like Python's `//` and Z3's `div` by a
            // positive constant. Ceiling division is -((-a) floor d).
            Expr::FloorDiv(a, d) => format!("(floor_div {} {d})", t(a)),
            Expr::CeilDiv(a, d) => format!("(neg_ℤ (floor_div (neg_ℤ {}) {d}))", t(a)),
            Expr::Cmp(op, a, b) => match op {
                CmpOp::Lt => format!("(ltb_ℤ {} {})", t(a), t(b)),
                CmpOp::Le => format!("(leb_ℤ {} {})", t(a), t(b)),
                CmpOp::Eq => format!("(eqb_ℤ {} {})", t(a), t(b)),
                CmpOp::Ge => format!("(leb_ℤ {} {})", t(b), t(a)),
                CmpOp::Gt => format!("(ltb_ℤ {} {})", t(b), t(a)),
            },
            Expr::And(ps) => {
                format!("({})", ps.iter().map(|p| t(p)).collect::<Vec<_>>().join(" && "))
            }
            Expr::Or(ps) => {
                format!("({})", ps.iter().map(|p| t(p)).collect::<Vec<_>>().join(" || "))
            }
            Expr::Not(a) => format!("(not {})", t(a)),
            Expr::Implies(a, b) => format!("(not {} || {})", t(a), t(b)),
            Expr::If(c, a, b) => format!("(cond {} {} {})", t(c), t(a), t(b)),
        }
    }

    /// A proposition, for promises.
    fn prop(&self, e: &Expr) -> String {
        let t = |x: &Expr| self.term(x);
        let p = |x: &Expr| self.prop(x);
        match e {
            Expr::BoolConst(true) => "Unit {0}".to_string(),
            Expr::BoolConst(false) => "⊥".to_string(),
            Expr::Cmp(op, a, b) => match op {
                CmpOp::Lt => format!("({} <ℤ {})", t(a), t(b)),
                CmpOp::Le => format!("({} ≤ℤ {})", t(a), t(b)),
                CmpOp::Eq => format!("({} ≡ {})", t(a), t(b)),
                CmpOp::Ge => format!("({} ≤ℤ {})", t(b), t(a)),
                CmpOp::Gt => format!("({} <ℤ {})", t(b), t(a)),
            },
            Expr::And(ps) => {
                format!("({})", ps.iter().map(|x| p(x)).collect::<Vec<_>>().join(" × "))
            }
            Expr::Or(ps) => {
                format!("({})", ps.iter().map(|x| p(x)).collect::<Vec<_>>().join(" ⊎ "))
            }
            Expr::Not(a) => format!("(¬ {})", p(a)),
            Expr::Implies(a, b) => format!("({} → {})", p(a), p(b)),
            // A Boolean-valued term, such as a let: it holds when it is `true`.
            other => format!("({} ≡ true)", t(other)),
        }
    }
}

/// The imports that every generated AnTT file starts with. They name only
/// AnTT's standard library and RattleIntegers, the integers of Rattle's
/// contracts, so the same text checks in a plain AnTT project (the proof tier)
/// and as a Rattle crate's specs (the compiled-proof tier).
pub const IMPORTS: &str = "\
from Prim.Native.Nat use suc, zero, ℕ
from std.Bool use Bool, cond, false, not, true, ◌&&◌, ◌||◌
from std.Logic use ◌⊎◌
from std.Path use refl, ◌≡◌
from RattleIntegers.Integer use
    ℤ, eqb_ℤ, floor_div, leb_ℤ, ltb_ℤ, neg_ℤ, negsuc, pos, ◌*ℤ◌, ◌+ℤ◌, ◌-ℤ◌, ◌<ℤ◌, ◌≤ℤ◌
";

/// `specs/Lib.antt` of the reference crate: the program's semantics.
pub fn reference_specs(prog: &Program, story: &str) -> String {
    let tr = Translator { prog };
    let ints = vec!["ℤ"; prog.inputs.len()].join(" → ");
    let mut out = format!(
        "-- @generated by the proof-gap lab's checker (checker.rs) from the DSL source\n\
         -- `{}`: {story}\n-- Do not edit.\n\n{IMPORTS}\n",
        prog.name
    );
    // The domain.
    let bounds: Vec<String> = prog
        .inputs
        .iter()
        .flat_map(|(n, (lo, hi))| {
            [
                format!("({} ≤ℤ {})", int_literal(*lo), name(n)),
                format!("({} ≤ℤ {})", name(n), int_literal(*hi)),
            ]
        })
        .collect();
    out.push_str(&format!(
        "-- The inputs that the program is specified for.\n\
         abbrev pub InDomain : {ints} → Type 0\nInDomain {} = {}\n\n",
        tr.args(),
        bounds.join("\n    × ")
    ));
    // Each let and output is a function of the inputs, in order.
    for (n, e) in prog.lets.iter().chain(prog.outputs.iter()) {
        let ty = if tr.is_bool(e) { "Bool" } else { "ℤ" };
        out.push_str(&format!(
            "abbrev pub {} : {ints} → {ty}\n{} {} = {}\n\n",
            name(n),
            name(n),
            tr.args(),
            tr.term(e)
        ));
    }
    let outs: Vec<String> = prog.output_names().iter().map(|n| tr.var(n)).collect();
    let tuple = vec!["ℤ"; prog.outputs.len()].join(" × ");
    out.push_str(&format!(
        "-- What the program returns.\nabbrev pub {} : {ints} → {tuple}\n{} {} = ({})\n",
        prog.name,
        prog.name,
        tr.args(),
        outs.join(", ")
    ));
    out
}

/// How every promise is proved: `grind` splits the cases of each `cond` and
/// does the integer arithmetic, reading RattleIntegers through its lemmas.
/// The definitions are `abbrev`, so it sees through them. One tactic for every
/// promise and every variant: nothing is tuned to a particular program.
pub const TACTIC: &str = "grind (integers)";

/// `src/Lib.antt` of a plain AnTT project with one theorem: for every input in
/// the domain, the promise holds. `src/Reference.antt` beside it holds
/// `reference_specs`.
pub fn promise_theorem(prog: &Program, promise: &str, e: &Expr) -> String {
    let tr = Translator { prog };
    let binders = tr.args();
    format!(
        "-- @generated by the proof-gap lab's checker (checker.rs). Do not edit.\n\
         -- The promise `{promise}`, for every input in the domain.\n\
         pub mod Reference\n\n{IMPORTS}\
         from RattleIntegers.Proofs.Integer use integers\n\
         from proof.Reference use InDomain, {defs}\n\n\
         pub {promise} : ({binders} : ℤ) → InDomain {binders} → {}\n\
         {promise} {binders} inside = {TACTIC}\n",
        tr.prop(e),
        defs = prog
            .lets
            .iter()
            .chain(prog.outputs.iter())
            .map(|(n, _)| name(n))
            .collect::<Vec<_>>()
            .join(", "),
    )
}

/// The project file of a promise's AnTT project. `antt` is the folder of
/// Rattle's copy of AnTT.
pub fn promise_project(antt: &str, rattle: &str) -> String {
    format!(
        "{{\"name\": \"proof\", \"mounts\": {{\"std\": \"{antt}/lib\", \"native\": \"{antt}/lib/native\", \
         \"RattleIntegers\": \"{rattle}/logic/semantics/integers\"}}, \"native-extensions\": [\"nat\"]}}\n"
    )
}

/// The clauses of the compiled function: on its domain, it returns exactly
/// what the proved semantics return.
pub fn contract(prog: &Program) -> Vec<String> {
    let args = prog.input_names().join(" ");
    vec![
        format!("requires {{ InDomain {args} }}"),
        format!("ensures {{ result ≡ reference {args} }}"),
    ]
}
