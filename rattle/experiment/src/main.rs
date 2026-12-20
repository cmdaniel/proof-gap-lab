//! Run every variant through every tier and write a detection matrix.
//!
//!   experiment <verdicts.tsv> <output folder> <rattle version> <antt version> <machine>
//!
//! `run.sh` calls it after the checkers have run. It writes RESULTS.md and
//! results.json into the output folder.

use std::collections::HashMap;
use std::time::Instant;

use proofgap::catalog::COMPILED;
use proofgap::legacy::LedgerService;
use proofgap::report::{Toolchain, matrix, only_catcher, report, to_json};
use proofgap::spec;
use proofgap::tiers::{Artifact, Outcome, TIERS, Variant, run_tier};
use proofgap::verdicts::Verdicts;
use variants::table::COMPILED_FNS;

/// Every variant of the experiment, in the same order as the other editions.
fn variants() -> Vec<Variant> {
    let mut out: Vec<Variant> = vec![];
    for c in COMPILED.iter() {
        let (_, f, src) = COMPILED_FNS.iter().find(|(n, _, _)| *n == c.name).expect("compiled");
        out.push(Variant {
            name: c.name.to_string(),
            ident: Some(c.ident.to_string()),
            layer: c.layer.to_string(),
            story: c.story.to_string(),
            artifact: Artifact::Compiled(*f),
            source: Some((c.source)()),
            reference: (c.source)(),
            generated: Some(src.to_string()),
        });
    }
    for (name, story, strict) in [
        ("legacy service", "Hand-written Rust-dialect code, correct.", false),
        (
            "legacy: strict check",
            "Hand-written Rust-dialect code with '<' instead of '<=' in the affordability check: \
             you can no longer spend your whole balance.",
            true,
        ),
    ] {
        out.push(Variant {
            name: name.to_string(),
            ident: None,
            layer: "legacy".to_string(),
            story: story.to_string(),
            artifact: Artifact::Legacy(LedgerService { strict_affordability: strict }),
            source: None,
            reference: spec::spec(),
            generated: None,
        });
    }
    out
}

fn mark(o: Outcome) -> &'static str {
    match o {
        Outcome::Caught => "CAUGHT",
        Outcome::Missed => "·",
        Outcome::NotApplicable => "n/a",
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert!(args.len() == 6, "usage: experiment <verdicts.tsv> <out> <rattle> <antt> <machine>");
    let verdicts = Verdicts::load(&args[1]);
    let tools = Toolchain {
        rattle: args[3].clone(),
        antt: args[4].clone(),
        machine: args[5].clone(),
    };

    let t0 = Instant::now();
    let vs = variants();
    let mut results = HashMap::new();
    for v in &vs {
        let mut row = HashMap::new();
        for tier in TIERS {
            let r = run_tier(tier, v, &verdicts);
            eprintln!("  {:<30} {:<15} {:<7} {}", v.name, tier, mark(r.status), r.detail);
            row.insert(tier.to_string(), r);
        }
        results.insert(v.name.clone(), row);
    }
    let seconds = t0.elapsed().as_secs_f64();

    let out = &args[2];
    std::fs::write(format!("{out}/RESULTS.md"), report(&vs, &results, seconds, &tools)).unwrap();
    std::fs::write(format!("{out}/results.json"), to_json(&vs, &results, seconds, &tools)).unwrap();
    println!();
    println!("{}", matrix(&vs, &results));
    println!();
    println!("{}", only_catcher(&vs, &results).join("\n"));
    println!("\nWrote RESULTS.md and results.json ({seconds:.1}s)");
}
