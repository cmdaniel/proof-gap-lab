//! Boundary inputs for the conformance tier: inputs that sit exactly on, and
//! either side of, every decision boundary in the program, with the sibling
//! conditions held true (an MC/DC-flavoured corpus).
//!
//! The Python and Rust editions ask Z3 for these. Rattle has no SMT solver, and
//! AnTT proves rather than searches, so this edition enumerates instead: every
//! input of a small grid near the simplest values of the domain, in a fixed
//! order, keeping the first two that hit each target. A target that no grid
//! point hits is skipped, where Z3 would have looked further.

use std::collections::HashMap;

use crate::dsl::{Expr, Program, walk};
use crate::interp::{Value, environment, holds, value};

/// How far the grid reaches from the simplest value of each input.
pub const GRID: i64 = 16;

enum Target {
    /// `a - b == k`, with the other conditions of the same `And` true.
    Diff(Expr, Expr, i128, Vec<Expr>),
    /// `num > 0` and `num % d == r`.
    Rem(Expr, i128, i128),
}

fn hit(t: &Target, env: &HashMap<String, Value>) -> bool {
    match t {
        Target::Diff(a, b, k, others) => {
            value(a, env) - value(b, env) == *k && others.iter().all(|o| holds(o, env))
        }
        Target::Rem(num, d, r) => {
            let n = value(num, env);
            n > 0 && n.rem_euclid(*d) == *r
        }
    }
}

fn targets(prog: &Program) -> Vec<Target> {
    let exprs: Vec<&Expr> = prog.lets.iter().chain(prog.outputs.iter()).map(|(_, e)| e).collect();
    let mut nodes: Vec<&Expr> = vec![];
    for e in exprs {
        nodes.extend(walk(e));
    }
    let mut out = vec![];
    // Comparisons inside an And are targeted with their siblings held true.
    let mut in_and: Vec<*const Expr> = vec![];
    for node in &nodes {
        if let Expr::And(parts) = node {
            for (i, part) in parts.iter().enumerate() {
                if let Expr::Cmp(_, a, b) = part {
                    in_and.push(part as *const Expr);
                    let others: Vec<Expr> = parts
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| *j != i)
                        .map(|(_, p)| p.clone())
                        .collect();
                    for k in [-1, 0, 1] {
                        out.push(Target::Diff((**a).clone(), (**b).clone(), k, others.clone()));
                    }
                }
            }
        }
    }
    for node in &nodes {
        if let Expr::Cmp(_, a, b) = node {
            if !in_and.contains(&(*node as *const Expr)) {
                for k in [-1, 0, 1] {
                    out.push(Target::Diff((**a).clone(), (**b).clone(), k, vec![]));
                }
            }
        }
        if let Expr::CeilDiv(a, d) | Expr::FloorDiv(a, d) = node {
            let d = *d as i128;
            for r in [0, 1, d - 1] {
                out.push(Target::Rem((**a).clone(), d, r));
            }
        }
    }
    out
}

fn axis(lo: i64, hi: i64) -> Vec<i64> {
    let from = if lo > -GRID { lo } else { -GRID };
    let to = if hi < GRID { hi } else { GRID };
    (from..=to).collect()
}

/// Up to `per_target` grid inputs for each target, without repeats.
pub fn boundary_witnesses(prog: &Program, per_target: usize) -> Vec<[i64; 3]> {
    let axes: Vec<Vec<i64>> = prog.inputs.iter().map(|(_, (lo, hi))| axis(*lo, *hi)).collect();
    let mut grid: Vec<([i64; 3], HashMap<String, Value>)> = vec![];
    for &s in &axes[0] {
        for &d in &axes[1] {
            for &a in &axes[2] {
                let w = [s, d, a];
                grid.push((w, environment(prog, w)));
            }
        }
    }
    let mut out: Vec<[i64; 3]> = vec![];
    for t in targets(prog) {
        let mut found = 0;
        for (w, env) in &grid {
            if found == per_target {
                break;
            }
            if hit(&t, env) {
                found += 1;
                if !out.contains(w) {
                    out.push(*w);
                }
            }
        }
    }
    out
}
