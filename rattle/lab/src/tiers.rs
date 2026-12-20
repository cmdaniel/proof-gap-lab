//! Five reliability tiers, each run against one variant of the system.
//! A port of `python/src/proofgap/tiers.py`, with one tier added.
//!
//!   unit            example-based tests written from business requirements
//!   property        random inputs (`random.rs`) checked against the core promises
//!   proof           AnTT proves the promises for ALL inputs of the *source*
//!   conformance     the *executable* compared with the proved semantics, on
//!                   enumerated boundary inputs plus random inputs
//!   compiled proof  Rattle proves that the x86 code built from the compiler's
//!                   *output* computes the proved semantics, for ALL inputs
//!
//! The two proof tiers run outside this program: Rattle's standard library
//! cannot start a process, so `run.sh` calls the checkers and records their
//! verdicts, and `verdicts.rs` reads them back.

use crate::dsl::Program;
use crate::interp::{broken_promises, run};
use crate::legacy::LedgerService;
use crate::random::run_random;
use crate::spec;
use crate::verdicts::{Check, Verdicts};
use crate::witness::boundary_witnesses;

/// What actually executes.
pub enum Artifact {
    /// A function that the untrusted compiler emitted and Rattle compiled.
    Compiled(fn(i64, i64, i64) -> (i64, i64, i64)),
    /// The hand-written service, through its adapter.
    Legacy(LedgerService),
}

impl Artifact {
    pub fn call(&self, src: i64, dst: i64, amount: i64) -> (i64, i64, i64) {
        match self {
            Artifact::Compiled(f) => f(src, dst, amount),
            Artifact::Legacy(svc) => svc.as_function(src, dst, amount),
        }
    }
}

pub struct Variant {
    pub name: String,
    /// The identifier of its generated crates, for a compiled variant.
    pub ident: Option<String>,
    /// where the bug lives: "-", "source", "compiler", "legacy"
    pub layer: String,
    pub story: String,
    pub artifact: Artifact,
    /// what the proof sees (None: not written in the DSL)
    pub source: Option<Program>,
    /// the proved spec the artifact is meant to implement
    pub reference: Program,
    /// compiler output, for display
    pub generated: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Caught,
    Missed,
    NotApplicable,
}

impl Outcome {
    pub fn key(self) -> &'static str {
        match self {
            Outcome::Caught => "caught",
            Outcome::Missed => "missed",
            Outcome::NotApplicable => "n/a",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TierResult {
    pub status: Outcome,
    pub detail: String,
    /// the input that exposed the bug, when there is one
    pub witness: Option<[i64; 3]>,
    pub seconds: f64,
}

fn result(status: Outcome, detail: String, witness: Option<[i64; 3]>) -> TierResult {
    TierResult { status, detail, witness, seconds: 0.0 }
}

pub fn fmt_inputs(w: [i64; 3]) -> String {
    format!("{{src={}, dst={}, amount={}}}", w[0], w[1], w[2])
}

pub fn fmt_outputs(o: (i64, i64, i64)) -> String {
    format!("({}, {}, {})", o.0, o.1, o.2)
}

// --- Tier 1: unit tests -----------------------------------------------------
pub const UNIT_CASES: [((i64, i64, i64), (i64, i64, i64)); 5] = [
    ((50_000, 0, 10_000), (39_975, 10_000, 25)), // £100 transfer, 25p fee
    ((5_000, 1_000, 1_000), (3_997, 2_000, 3)),  // 2.5p fee rounds up to 3p
    ((100, 0, 200), (100, 0, 0)),                // insufficient funds
    ((100, 0, 0), (100, 0, 0)),                  // zero amount
    ((100, 0, -50), (100, 0, 0)),                // negative amount
];

pub fn unit_tier(v: &Variant) -> TierResult {
    let mut failures: Vec<(String, [i64; 3])> = vec![];
    for ((s, d, a), expected) in UNIT_CASES {
        let got = v.artifact.call(s, d, a);
        if got != expected {
            failures.push((
                format!(
                    "transfer({s}, {d}, {a}) = {}, expected {}",
                    fmt_outputs(got),
                    fmt_outputs(expected)
                ),
                [s, d, a],
            ));
        }
    }
    let n = UNIT_CASES.len();
    match failures.first() {
        Some((msg, w)) => result(
            Outcome::Caught,
            format!("{}/{n} failed; e.g. {msg}", failures.len()),
            Some(*w),
        ),
        None => result(Outcome::Missed, format!("{n}/{n} passed"), None),
    }
}

// --- Tier 2: property-based tests ---------------------------------------------
pub fn property_tier(v: &Variant, cases: u32) -> TierResult {
    let promises = spec::spec();
    let check = |s: i64, d: i64, a: i64| -> Option<String> {
        let broken = broken_promises(
            &promises,
            &[("src", s), ("dst", d), ("amount", a)],
            v.artifact.call(s, d, a),
        );
        if broken.is_empty() { None } else { Some(format!("broke {}", broken.join(", "))) }
    };
    match run_random(&promises, cases, &check) {
        Some((w, msg)) => result(Outcome::Caught, format!("{msg} at {}", fmt_inputs(w)), Some(w)),
        None => result(Outcome::Missed, format!("{cases} random inputs, all promises held"), None),
    }
}

// --- Tier 3: proof --------------------------------------------------------------
pub fn proof_tier(v: &Variant, verdicts: &Verdicts) -> TierResult {
    let (Some(source), Some(ident)) = (&v.source, &v.ident) else {
        return result(
            Outcome::NotApplicable,
            "not written in the proof language; nothing to prove".into(),
            None,
        );
    };
    let mut seconds = 0.0;
    let mut refuted: Option<(String, [i64; 3])> = None;
    let mut unproved: Vec<String> = vec![];
    for (promise, _) in &source.promises {
        let check: &Check = verdicts.proof(ident, promise);
        seconds += check.seconds;
        if check.accepted {
            continue;
        }
        // AnTT refused the proof. Its arithmetic tactic prints values at which
        // the goal fails; they are a counterexample only if the source really
        // breaks the promise there, which the interpreter decides.
        let real = check.values.filter(|w| {
            !broken_promises(
                source,
                &[("src", w[0]), ("dst", w[1]), ("amount", w[2])],
                run(source, *w),
            )
            .is_empty()
        });
        match (real, &refuted) {
            (Some(w), None) => refuted = Some((promise.clone(), w)),
            (None, _) => unproved.push(promise.clone()),
            _ => {}
        }
    }
    let mut r = if let Some((promise, w)) = refuted {
        result(
            Outcome::Caught,
            format!("{promise} refuted, counterexample {}", fmt_inputs(w)),
            Some(w),
        )
    } else if !unproved.is_empty() {
        // As when Z3 answers "unknown" in the other editions: no verdict.
        result(
            Outcome::Missed,
            format!("AnTT refused {} with no real counterexample", unproved.join(", ")),
            None,
        )
    } else {
        result(
            Outcome::Missed,
            format!(
                "all {} promises proved by AnTT for every input in the domain",
                source.promises.len()
            ),
            None,
        )
    };
    r.seconds = seconds;
    r
}

// --- Tier 4: conformance (differential) testing ---------------------------------
pub fn conformance_tier(v: &Variant, cases: u32) -> TierResult {
    let check = |s: i64, d: i64, a: i64| -> Option<String> {
        let (want, got) = (run(&v.reference, [s, d, a]), v.artifact.call(s, d, a));
        if want == got {
            None
        } else {
            Some(format!(
                "executable {} != proved semantics {}",
                fmt_outputs(got),
                fmt_outputs(want)
            ))
        }
    };
    let witnesses = boundary_witnesses(&v.reference, 2);
    for w in &witnesses {
        if let Some(msg) = check(w[0], w[1], w[2]) {
            return result(
                Outcome::Caught,
                format!("enumerated boundary input {}: {msg}", fmt_inputs(*w)),
                Some(*w),
            );
        }
    }
    match run_random(&v.reference, cases, &check) {
        Some((w, msg)) => {
            result(Outcome::Caught, format!("random input {}: {msg}", fmt_inputs(w)), Some(w))
        }
        None => result(
            Outcome::Missed,
            format!("{} boundary + {cases} random inputs agreed", witnesses.len()),
            None,
        ),
    }
}

// --- Tier 5: compiled proof (Rattle edition only) --------------------------------
pub fn compiled_proof_tier(v: &Variant, verdicts: &Verdicts) -> TierResult {
    let Some(ident) = &v.ident else {
        return result(
            Outcome::NotApplicable,
            "not compiled from the DSL; Rust-dialect code states no contract".into(),
            None,
        );
    };
    let check = verdicts.compiled(ident);
    let mut r = if check.accepted {
        result(
            Outcome::Missed,
            "Rattle proved the compiled code equal to the proved semantics for every input in the domain, down to its x86 model"
                .into(),
            None,
        )
    } else {
        // Rattle prints the values at which its goal fails. They are a
        // counterexample only if the executable and the proved semantics
        // really differ there.
        let real = check.values.and_then(|w| {
            let (want, got) = (run(&v.reference, w), v.artifact.call(w[0], w[1], w[2]));
            if want != got { Some((w, want, got)) } else { None }
        });
        match real {
            Some((w, want, got)) => result(
                Outcome::Caught,
                format!(
                    "Rattle refused the build: {}, counterexample {}: executable {} != proved semantics {}",
                    check.detail,
                    fmt_inputs(w),
                    fmt_outputs(got),
                    fmt_outputs(want)
                ),
                Some(w),
            ),
            // As for an unproved promise: a refusal without a real
            // counterexample is no verdict about the code.
            None => result(
                Outcome::Missed,
                format!("Rattle refused the build with no real counterexample: {}", check.detail),
                None,
            ),
        }
    };
    r.seconds = check.seconds;
    r
}

pub const TIERS: [&str; 5] = ["unit", "property", "proof", "conformance", "compiled proof"];

pub fn run_tier(tier: &str, v: &Variant, verdicts: &Verdicts) -> TierResult {
    let t0 = std::time::Instant::now();
    let mut r = match tier {
        "unit" => unit_tier(v),
        "property" => property_tier(v, 1_000),
        "proof" => return proof_tier(v, verdicts),
        "conformance" => conformance_tier(v, 1_000),
        "compiled proof" => return compiled_proof_tier(v, verdicts),
        _ => panic!("unknown tier {tier}"),
    };
    r.seconds = t0.elapsed().as_secs_f64();
    r
}
