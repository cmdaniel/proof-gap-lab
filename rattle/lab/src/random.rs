//! Deterministic random testing with shrinking: the Rattle edition's stand-in
//! for Hypothesis (Python) and proptest (Rust). Rattle has no property-testing
//! library yet, so this is a small one.
//!
//! Inputs are drawn uniformly from each input's domain by a splitmix64 stream
//! with a fixed seed, so re-running gives the same table. When an input fails,
//! it is shrunk one coordinate at a time toward the simplest value in its
//! domain (0, or the nearest bound), by binary search, keeping each step that
//! still fails. That is the shrinking that proptest applies to integers.

use crate::dsl::Program;

pub const SEED: u64 = 42;

pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> SplitMix64 {
        SplitMix64 { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `lo..=hi`. The span here is at most about 2^41, so the bias
    /// of taking a remainder is below 2^-22.
    pub fn in_range(&mut self, lo: i64, hi: i64) -> i64 {
        let span = (hi - lo) as u64 + 1;
        lo + (self.next_u64() % span) as i64
    }
}

/// The simplest value of a domain: 0 if it holds 0, else its bound nearer 0.
fn simplest(lo: i64, hi: i64) -> i64 {
    if lo > 0 {
        lo
    } else if hi < 0 {
        hi
    } else {
        0
    }
}

/// Shrink a failing input. `fails` must hold at `w`.
pub fn shrink(prog: &Program, w: [i64; 3], fails: &dyn Fn([i64; 3]) -> bool) -> [i64; 3] {
    let mut w = w;
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..3 {
            let (lo, hi) = prog.inputs[i].1;
            let target = simplest(lo, hi);
            if w[i] == target {
                continue;
            }
            let mut trial = w;
            trial[i] = target;
            if fails(trial) {
                w = trial;
                changed = true;
                continue;
            }
            // Binary search between `target` (passes) and `w[i]` (fails) for
            // the failing value nearest the target.
            let (mut pass, mut fail) = (target, w[i]);
            while (fail - pass).abs() > 1 {
                let mid = pass + (fail - pass) / 2;
                trial[i] = mid;
                if fails(trial) {
                    fail = mid;
                } else {
                    pass = mid;
                }
            }
            if fail != w[i] {
                w[i] = fail;
                changed = true;
            }
        }
    }
    w
}

/// Run `check` on `cases` random inputs from the program's domain. Returns the
/// shrunk failing input and its message, or None.
pub fn run_random(
    prog: &Program,
    cases: u32,
    check: &dyn Fn(i64, i64, i64) -> Option<String>,
) -> Option<([i64; 3], String)> {
    let mut rng = SplitMix64::new(SEED);
    for _ in 0..cases {
        let w = [
            rng.in_range(prog.inputs[0].1.0, prog.inputs[0].1.1),
            rng.in_range(prog.inputs[1].1.0, prog.inputs[1].1.1),
            rng.in_range(prog.inputs[2].1.0, prog.inputs[2].1.1),
        ];
        if check(w[0], w[1], w[2]).is_some() {
            let fails = |v: [i64; 3]| check(v[0], v[1], v[2]).is_some();
            let small = shrink(prog, w, &fails);
            let msg = check(small[0], small[1], small[2]).unwrap();
            return Some((small, msg));
        }
    }
    None
}
