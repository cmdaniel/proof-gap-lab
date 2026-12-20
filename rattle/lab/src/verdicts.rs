//! The verdicts of the two proof tiers, which `run.sh` records.
//!
//! For the proof tier `run.sh` runs `antt check --no-cache` on each promise's
//! AnTT project. For the compiled-proof tier it builds each compiled crate with
//! Bazel, which runs the Rattle compiler and, through it, AnTT. It writes one
//! line per check to `verdicts.tsv`:
//!
//!   proof     <ident> <promise> <exit status> <seconds> <log file>
//!   compiled  <ident> -         <exit status> <seconds> <log file>
//!
//! Exit status 0 means the checker accepted every proof.

use std::collections::HashMap;

pub struct Check {
    pub accepted: bool,
    pub seconds: f64,
    /// The values (src, dst, amount) at which the checker says the goal fails.
    pub values: Option<[i64; 3]>,
    /// The first line of the refusal, for the report.
    pub detail: String,
}

pub struct Verdicts {
    checks: HashMap<String, Check>,
}

fn key(tier: &str, ident: &str, promise: &str) -> String {
    format!("{tier}/{ident}/{promise}")
}

impl Verdicts {
    pub fn load(path: &str) -> Verdicts {
        let text = std::fs::read_to_string(path)
            .unwrap_or_else(|_| panic!("no verdicts at {path}: run ./run.sh first"));
        let dir = match path.rfind('/') {
            Some(i) => &path[..i + 1],
            None => "",
        };
        let mut checks = HashMap::new();
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let f: Vec<&str> = line.split('\t').collect();
            assert!(f.len() == 6, "bad verdict line: {line}");
            let log = std::fs::read_to_string(format!("{dir}{}", f[5])).unwrap_or_default();
            let accepted = f[3] == "0";
            checks.insert(
                key(f[0], f[1], f[2]),
                Check {
                    accepted,
                    seconds: f[4].parse().unwrap_or(0.0),
                    values: if accepted { None } else { counterexample(&log) },
                    detail: if accepted { String::new() } else { refusal(&log) },
                },
            );
        }
        Verdicts { checks }
    }

    fn get(&self, k: String) -> &Check {
        self.checks.get(&k).unwrap_or_else(|| panic!("no verdict for {k}: run ./run.sh first"))
    }

    pub fn proof(&self, ident: &str, promise: &str) -> &Check {
        self.get(key("proof", ident, promise))
    }

    pub fn compiled(&self, ident: &str) -> &Check {
        self.get(key("compiled", ident, "-"))
    }
}

/// What a refusal says, for the report: Rattle's open goal, if it names one,
/// else the first error line.
pub fn refusal(log: &str) -> String {
    for line in log.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("goal ") {
            // "goal returns, line 18 : ⟦result ≡ reference src dst amount⟧ where …"
            let shown = match rest.find(" where ") {
                Some(i) => &rest[..i],
                None => rest,
            };
            return format!("goal {shown} does not follow");
        }
    }
    log.lines()
        .find(|l| l.trim_start().starts_with("error"))
        .map(|l| l.trim().to_string())
        .unwrap_or_else(|| "the build failed".to_string())
}

/// The values of `src`, `dst` and `amount` at which AnTT says the goal fails.
///
/// When `grind` or `omega` cannot prove a goal, AnTT prints the values of the
/// atoms at which every hypothesis holds and the goal fails, such as
/// `` `src` = `pos 402` ``. An input that it does not print is unconstrained
/// there, so it takes the simplest value, 0. The caller checks the result
/// against the interpreter before it calls it a counterexample.
pub fn counterexample(log: &str) -> Option<[i64; 3]> {
    // AnTT wraps long lines, also between a name and its value.
    let flat = log.split_whitespace().collect::<Vec<_>>().join(" ");
    let log = flat.as_str();
    let (src, dst, amount) = (value_of(log, "src"), value_of(log, "dst"), value_of(log, "amount"));
    if src.is_none() && dst.is_none() && amount.is_none() {
        return None;
    }
    Some([src.unwrap_or(0), dst.unwrap_or(0), amount.unwrap_or(0)])
}

/// Reads `` `name` = `pos 12` `` (12) or `` `name` = `negsuc 4` `` (-5). Rattle
/// names an argument `known.args.name` and qualifies the constructors, as in
/// `` `known.args.src` = `RattleIntegers.Integer.pos 6` ``.
fn value_of(log: &str, name: &str) -> Option<i64> {
    for pattern in [format!("`{name}` = `"), format!("`known.args.{name}` = `")] {
        let Some(at) = log.find(pattern.as_str()) else { continue };
        let rest = &log[at + pattern.len()..];
        let end = rest.find('`')?;
        let words: Vec<&str> = rest[..end].split_whitespace().collect();
        let parsed = match words.as_slice() {
            [ctor, n] if ctor.ends_with("pos") => n.parse::<i64>().ok(),
            [ctor, n] if ctor.ends_with("negsuc") => n.parse::<i64>().ok().map(|n| -n - 1),
            _ => None,
        };
        if parsed.is_some() {
            return parsed;
        }
    }
    None
}
