"""Compare the Python, Rust and Rattle labs: detection matrix, witnesses,
output checksums and performance. Standard library only.

    python3 scripts/compare.py           # writes COMPARISON.md
    python3 scripts/compare.py --check   # CI: fail if deterministic tiers disagree

Inputs: python/results.json, rust/results.json, (optional) rattle/results.json,
and (optional, for the performance section) python/bench.json, rust/bench.json.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TIERS = ["unit", "property", "proof", "conformance"]
# These tiers are deterministic given the same spec and the same unit cases,
# so every edition must agree. Property testing uses a different random
# search in each edition (Hypothesis, proptest, splitmix64).
MUST_AGREE = ["unit", "proof", "conformance"]

MAX = 10**12
HIGH_VALUE = 10**8


def load(path: Path):
    return json.loads(path.read_text()) if path.exists() else None


def fmt_w(w) -> str:
    return "–" if w is None else f"({w['src']}, {w['dst']}, {w['amount']})"


def trigger_probability() -> tuple[float, int]:
    """Exact chance that one uniform sample from the domain hits the
    high-value drift bug: amount >= £1m, amount % 400 != 0, and
    src == amount + ceil(amount / 400) - 1 exactly."""
    def ceil400(a):
        return -((-a) // 400)
    lo, hi = HIGH_VALUE, MAX
    while lo < hi:  # largest amount whose trigger balance still fits the domain
        mid = (lo + hi + 1) // 2
        if mid + ceil400(mid) - 1 <= MAX:
            lo = mid
        else:
            hi = mid - 1
    a_max = lo
    multiples = a_max // 400 - (HIGH_VALUE - 1) // 400
    count = (a_max - HIGH_VALUE + 1) - multiples
    return count / ((2 * MAX + 1) * (MAX + 1)), count


def human_time(seconds: float) -> str:
    for unit, n in (("years", 365 * 86400), ("days", 86400), ("hours", 3600), ("minutes", 60)):
        if seconds >= n:
            return f"{seconds / n:,.1f} {unit}"
    return f"{seconds:,.1f} s"


SHORT = {"caught": "CAUGHT", "missed": "·", "n/a": "n/a"}


def editions(py, rs, rt) -> list[tuple[str, str, dict]]:
    """(name, abbreviation, results) for every edition that has results."""
    out = [("Python", "Py", py), ("Rust", "Rs", rs)]
    return out + [("Rattle", "Rt", rt)] if rt else out


def matrix_section(eds, rt) -> tuple[list[str], list[str]]:
    """One detection matrix for all editions. Every edition is compared with
    Python; the deterministic tiers must agree, property testing may not."""
    order = eds[0][2]["order"]
    head = TIERS + (["compiled proof (Rattle only)"] if rt else [])
    lines = ["| variant | " + " | ".join(head) + " |", "|---|" + "---|" * len(head)]
    problems, notes = [], []
    for name in order:
        cells = []
        for t in TIERS:
            statuses = [r["variants"][name]["tiers"][t]["status"] for _, _, r in eds]
            if len(set(statuses)) == 1:
                a = statuses[0]
                cells.append(f"{SHORT[a]} ✓" if a == "caught" else SHORT[a])
                continue
            cells.append("**" + " / ".join(f"{ab} {SHORT[s]}" for (_, ab, _), s in zip(eds, statuses)) + "**")
            for (lang, _, _), s in zip(eds[1:], statuses[1:]):
                if s != statuses[0]:
                    (problems if t in MUST_AGREE else notes).append(
                        f"{name} / {t}: Python {statuses[0]}, {lang} {s}")
        if rt:
            five = rt["variants"][name]["tiers"]["compiled proof"]["status"]
            cells.append(f"**{SHORT[five]}**" if five == "caught" else SHORT[five])
        lines.append(f"| {name} | " + " | ".join(cells) + " |")
    return lines, problems + [f"(allowed) {n}" for n in notes]


def witness_section(py, rs, rt) -> tuple[list[str], int, int]:
    head = "| variant | tier | Python | Rust | Python = Rust? |"
    if rt:
        head = "| variant | tier | Python | Rust | Python = Rust? | Rattle |"
    lines = [head, "|---|" + "---|" * (head.count("|") - 2)]
    same = total = 0
    for name in py["order"]:
        for t in TIERS:
            ws = [py["variants"][name]["tiers"][t]["witness"], rs["variants"][name]["tiers"][t]["witness"]]
            wr = rt["variants"][name]["tiers"][t]["witness"] if rt else None
            if ws[0] is None and ws[1] is None and wr is None:
                continue
            total += 1
            eq = ws[0] == ws[1]
            same += eq
            row = f"| {name} | {t} | {fmt_w(ws[0])} | {fmt_w(ws[1])} | {'yes' if eq else 'no'} |"
            lines.append(row + (f" {fmt_w(wr)} |" if rt else ""))
    return lines, same, total


def rattle_witness_note(py, rt) -> str:
    """How Rattle's witnesses relate to Python's, worked out from the data."""
    def same(tier):
        pairs = [(py["variants"][n]["tiers"][tier]["witness"], rt["variants"][n]["tiers"][tier]["witness"])
                 for n in py["order"]]
        pairs = [(a, b) for a, b in pairs if a or b]
        return sum(a == b for a, b in pairs), len(pairs)
    ps, pt = same("proof")
    cs, ct = same("conformance")
    return (f" Rattle's proof witnesses differ from Z3's ({ps} of {pt} identical), as expected: AnTT prints any values at "
            "which a goal fails, where Z3 returns its own model, and each one is replayed on the interpreter "
            "before it counts. Its conformance inputs come from enumerating a small grid, not from a solver, "
            f"yet {cs} of {ct} are the same inputs Z3 chose.")


def compiled_proof_section(rt) -> list[str]:
    """Rattle's fifth tier: which builds it proved and which it refused."""
    lines = ["| variant | result | Rattle's counterexample | executable returns | proved semantics | build time |",
             "|---|---|---|---|---|---|"]
    for name in rt["order"]:
        tier = rt["variants"][name]["tiers"]["compiled proof"]
        if tier["status"] == "n/a":
            lines.append(f"| {name} | n/a: not compiled from the DSL | – | – | – | – |")
            continue
        if tier["status"] == "missed":
            lines.append(f"| {name} | proved | – | – | – | {tier['seconds']:.1f} s |")
            continue
        detail = tier["detail"]
        ran = detail.split("executable ")[1].split(" != ")[0]
        proved = detail.split("proved semantics ")[1]
        lines.append(f"| {name} | **refused** | {fmt_w(tier['witness'])} | {ran} | {proved} | {tier['seconds']:.1f} s |")
    return lines


def tier_time_section(eds) -> list[str]:
    """Total time each tier takes over all nine variants, per edition."""
    tiers = TIERS + (["compiled proof"] if len(eds) == 3 else [])
    lines = ["| tier | " + " | ".join(n for n, _, _ in eds) + " |", "|---|" + "---|" * len(eds)]
    for t in tiers:
        cells = []
        for _, _, r in eds:
            secs = [v["tiers"][t]["seconds"] for v in r["variants"].values() if t in v["tiers"]]
            cells.append("–" if not secs else (f"{sum(secs) * 1000:,.1f} ms" if sum(secs) < 1 else f"{sum(secs):,.1f} s"))
        lines.append(f"| {t} | " + " | ".join(cells) + " |")
    return lines


def perf_section(pb, rb) -> list[str]:
    p, r = pb["results"], rb["results"]

    def row(label, pv, rv, unit, fmt="{:,.2f}", higher_is_better=False):
        ratio = (rv / pv) if higher_is_better else (pv / rv)
        return f"| {label} | {fmt.format(pv)} {unit} | {fmt.format(rv)} {unit} | {ratio:,.1f}× |"

    lines = [
        "| workload | Python | Rust | Rust advantage |",
        "|---|---|---|---|",
        row("compiled transfer, per call (1M calls)", p["exec_compiled"]["ns_per_call"], r["exec_compiled"]["ns_per_call"], "ns"),
        row("hand-written legacy, per call (1M calls)", p["exec_legacy"]["ns_per_call"], r["exec_legacy"]["ns_per_call"], "ns"),
        row("property tier, 1,000 cases", p["property_1000"]["ms"], r["property_1000"]["ms"], "ms"),
        row("property tier, 100,000 cases (high-value bug)", p["property_100k_high_value_drift"]["seconds"],
            r["property_100k_high_value_drift"]["seconds"], "s", "{:,.3f}"),
        row("raw random sampling rate", p["brute_force_high_value_drift"]["samples_per_second"] / 1e6,
            r["brute_force_high_value_drift"]["samples_per_second"] / 1e6, "M/s", higher_is_better=True),
        row("Z3 oracle evaluation, per call", p["oracle"]["us_per_call"], r["oracle"]["us_per_call"], "µs"),
        row("solver boundary inputs (14 witnesses)", p["boundary_witnesses"]["ms"], r["boundary_witnesses"]["ms"], "ms"),
        row("prove all 5 promises (spec)", p["prove_spec"]["ms"], r["prove_spec"]["ms"], "ms"),
        row("refute high-value drift", p["prove_high_value_drift"]["ms"], r["prove_high_value_drift"]["ms"], "ms"),
    ]
    return lines


def main() -> int:
    py = load(ROOT / "python/results.json")
    rs = load(ROOT / "rust/results.json")
    if not py or not rs:
        print("missing results.json; run both experiments first", file=sys.stderr)
        return 2
    assert py["order"] == rs["order"], "variant lists differ"
    rt = load(ROOT / "rattle/results.json")
    if rt:
        assert py["order"] == rt["order"], "variant lists differ (Rattle)"
    eds = editions(py, rs, rt)

    matrix, problems = matrix_section(eds, rt)
    hard = [p for p in problems if not p.startswith("(allowed)")]
    if "--check" in sys.argv:
        for p in problems:
            print(p)
        print("OK: deterministic tiers agree" if not hard else "FAIL: deterministic tiers disagree")
        return 1 if hard else 0

    names = " vs ".join(n for n, _, _ in eds)
    wit, same, total = witness_section(py, rs, rt)
    out = [
        f"# {names}",
        "",
        "Generated by `python3 scripts/compare.py` from each edition's `results.json` and the Python and "
        "Rust `bench.json` files. Do not edit by hand.",
        "",
        "## The three editions" if rt else "## The two editions",
        "",
        "| | Python | Rust |" + (" Rattle |" if rt else ""),
        "|---|---|---|" + ("---|" if rt else ""),
        f"| Toolchain | Python {py['versions']['python']} | {rs['versions']['rustc'].split(' (')[0]} |"
        + (f" {rt['versions']['rattle']}, {rt['versions']['antt']} |" if rt else ""),
        "| Proof tier | Z3 " + py['versions']['z3'].split()[0] + " | Z3 " + rs['versions']['z3'].split()[0] + " |"
        + (" AnTT theorems, one per promise |" if rt else ""),
        f"| Property testing | {py['versions']['property_testing']} | {rs['versions']['property_testing']} |"
        + (f" {rt['versions']['property_testing']} |" if rt else ""),
        "| Conformance boundary inputs | chosen by Z3 | chosen by Z3 |" + (" enumerated on a small grid |" if rt else ""),
        "| Compiled code checked by | tests only | tests only |" + (" tests, and a Rattle proof (`compiled proof`) |" if rt else ""),
        "",
        "## Detection matrix",
        "",
        ("`CAUGHT ✓` = every edition catches it. A bold cell in the first four tiers means the editions "
         "disagree, and lists each one (Py = Python, Rs = Rust, Rt = Rattle). `compiled proof` exists only "
         "in the Rattle edition." if rt else
         "`CAUGHT ✓` = both languages catch it. A bold cell means the languages disagree."),
        "",
        *matrix,
        "",
        f"**Deterministic tiers (unit, proof, conformance): {'agree on every cell' if not hard else 'DISAGREE'}"
        + (" in all three editions" if rt else "") + ".**",
        "",
    ]
    if problems:
        out += ["Differences, all in property testing, where each edition uses a different random search:", ""]
        out += [f"- {p}" for p in problems] + [""]
    out += [
        "## Witnesses",
        "",
        f"A witness is the input a tier reports when it catches a bug. {same} of {total} Python and Rust "
        "witnesses are identical: both pin Z3 to the same version and build the same terms in the same order, "
        "so the solver gives the same answers, and they differ only where Hypothesis and proptest search "
        "differently."
        + (rattle_witness_note(py, rt) if rt else ""),
        "",
        *wit,
        "",
    ]
    if rt:
        out += [
            "## Rattle's compiled-proof tier",
            "",
            "Each compiled function must prove `result ≡ reference src dst amount` for every input in the "
            "domain, down to Rattle's model of x86 code. A refused build is a caught bug only if the executable "
            "really disagrees with the proved semantics at Rattle's counterexample, which the lab checks.",
            "",
            *compiled_proof_section(rt),
            "",
        ]
    pb, rb = load(ROOT / "python/bench.json"), load(ROOT / "rust/bench.json")
    if pb and rb:
        p, r = pb["results"], rb["results"]
        checks = [
            ("compiled transfer, 1M inputs", p["exec_compiled"]["checksum"], r["exec_compiled"]["checksum"]),
            ("hand-written legacy, 1M inputs", p["exec_legacy"]["checksum"], r["exec_legacy"]["checksum"]),
            ("Z3 oracle, 2,000 inputs", p["oracle"]["checksum"], r["oracle"]["checksum"]),
        ]
        prob, count = trigger_probability()
        expected = 1 / prob
        out += [
            "## Same outputs across languages (Python and Rust)",
            "",
            "Both benchmarks draw the same 1,000,000 inputs from a splitmix64 stream (seed 42) and hash every "
            "output with FNV-1a.",
            "",
            "| executable | Python checksum | Rust checksum | equal? |",
            "|---|---|---|---|",
            *[f"| {n} | `{a}` | `{b}` | {'yes' if a == b else '**no**'} |" for n, a, b in checks],
            "",
            f"The compiled code and the hand-written legacy code agree in both languages "
            f"(`{p['exec_compiled']['checksum']}` four times). In both languages, the proved Z3 semantics "
            f"agree with the compiled code on the oracle sample "
            f"(Python: {'yes' if p['oracle']['matches_compiled'] else 'no'}, Rust: {'yes' if r['oracle']['matches_compiled'] else 'no'}).",
            "",
            "## Performance (Python and Rust)",
            "",
            "The Rattle edition has no benchmark: it ran in emulated x86, so its timings would mislead. "
            "Its tier times are in the next section.",
            "",
            f"Machine: {pb['machine']} (Python) / {rb['machine']} (Rust release build). Medians of repeated runs; "
            "single machine, so read ratios rather than absolute numbers.",
            "",
            *perf_section(pb, rb),
            "",
            "### Does speed close the gap?",
            "",
            f"A uniformly random input hits the high-value drift bug with probability **{prob:.2e}** "
            f"({count:,} trigger (amount, balance) pairs out of about 2×10²⁴; the payee balance is irrelevant), so random sampling needs about **{expected:.1e}** samples on average.",
            "",
            "| | samples tried | found? | rate | expected time to find |",
            "|---|---|---|---|---|",
        ]
        for lang, b in (("Python", p), ("Rust", r)):
            bf = b["brute_force_high_value_drift"]
            out.append(f"| {lang} | {bf['samples']:,} | {'yes' if bf['found'] else 'no'} | "
                       f"{bf['samples_per_second'] / 1e6:,.1f} M/s | {human_time(expected / bf['samples_per_second'])} |")
        out += [
            "",
            f"Z3 refutes it in {p['prove_high_value_drift']['ms']:.1f} ms (Python) / "
            f"{r['prove_high_value_drift']['ms']:.1f} ms (Rust).",
            "",
        ]
    out += [
        "## Time per tier",
        "",
        "Total over all nine variants, from one experiment run each."
        + (" Rattle's proof times include starting the AnTT checker or a Bazel build once per theorem or "
           "contract, under x86 emulation, so they are not comparable with Z3's in-process calls." if rt else ""),
        "",
        *tier_time_section(eds),
        "",
    ]
    (ROOT / "COMPARISON.md").write_text("\n".join(out) + "\n")
    print("\n".join(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
