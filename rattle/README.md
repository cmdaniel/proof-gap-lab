# proofgap (Rattle)

The proof-gap lab a third time, in [Rattle](https://github.com/anthropics/rattle), Anthropic's research-preview verified language, with proofs in AnTT ("ant"), the proof assistant that Rattle's contracts are written in. See the [root README](../README.md) for the experiment, [RESULTS.md](RESULTS.md) for this edition's full evidence, and [COMPARISON.md](../COMPARISON.md) for all three editions side by side.

> Rattle and AnTT are a research preview: unmaintained, not security audited, x86-64 Linux only. This edition is an experiment about them, not an endorsement, and is not affiliated with Anthropic's Rattle project.

## Results in brief

| | Python and Rust (Z3) | Rattle (AnTT) |
|---|---|---|
| Unit, property, proof and conformance verdicts | the reference | the same as Rust on all 36 cells, and the same as Python on all but one property cell |
| Promises refuted by the proof | 3, each with a counterexample | the same 3: 32 of 35 theorems proved, 3 refused, each refusal confirmed on the interpreter |
| Compiler bugs | pass the proof; caught only by tests | pass the proof of the source; then **Rattle refuses to build both** |
| Correctly compiled versions | tested | **proved equal to their source**, for every input, down to Rattle's x86 model (5 of 5) |
| Legacy code, unstated intent | caught only by conformance and unit tests | the same |

| Tier time (all 9 variants) | AnTT proofs | compiled-proof builds |
|---|---|---|
| this run, emulated x86 | 45 s for 35 theorems (about 1.3 s each) | 50 s for 7 builds (2–10 s each) |

## What is the same

The same DSL, the same transfer spec, the same nine variants and the same four tiers as the Python and Rust editions, with the same unit cases, the same domain and the same promises. The lab's code is a port of the Rust edition into Rattle's Rust dialect (`.rs` files, which Rattle compiles and proves memory safe but which carry no contracts).

| | Python | Rust | Rattle |
|---|---|---|---|
| The untrusted compiler emits | Python, run by `exec` | Rust, built by rustc in `build.rs` | Rattle, built by the Rattle compiler |
| The proof tier | Z3 proves the promises | Z3 proves the promises | AnTT proves the promises, one theorem each |
| A refused proof comes with | Z3's model | Z3's model | the values that AnTT prints, checked against the interpreter |
| Property testing | Hypothesis | proptest | a splitmix64 stream with shrinking (`random.rs`) |
| Boundary inputs | Z3 | Z3 | enumeration of a small grid (`witness.rs`) |

## What is new: the `compiled proof` tier

In Python and Rust, the proof covers the DSL source and nothing covers what the compiler emits: that is the compiler verification gap. Rattle can prove a function correct down to the x86 code that runs. So the untrusted compiler's output gets a contract from the checker:

```rust
ghost { from Rattle.reference_baseline.specs use InDomain, transfer as reference };

#[total]
pub fn transfer(src: i64, dst: i64, amount: i64) -> (i64, i64, i64)
    requires { InDomain src dst amount }
    ensures { result ≡ reference src dst amount }
{
    let fee_due = -(-(amount * 25)).div_euclid(10000);
    ...
}
```

`reference` is the same AnTT definition that the promise theorems are about, from the same crate. If the build succeeds, the executable computes the proved semantics for every input in the domain, so it keeps every promise that the proof tier proved. If the compiler slipped, Rattle refuses the build.

This checks each output of the compiler (translation validation), not the compiler itself. The compiler stays an ordinary, unverified code generator, as in the other editions.

## What Rattle still trusts

- **The front end.** Rattle's surface language has no formal semantics, so its translation of source to MIR is trusted. Its backends are proved.
- **The model of x86 and Linux.** The proofs end at a formal model of the processor and the process, which is tested against real hardware but not proved equal to it.
- **The checker's translation.** `checker.rs` turns the DSL into AnTT, as `to_z3` turns it into Z3 terms in the other editions. A proof is about the program as translated there.
- **The interpreter, as an oracle.** Conformance compares the executable with `interp.rs`, the semantics that `checker.rs` states. In the other editions the oracle evaluates the Z3 terms.

## Layout

| Path | Contents |
|---|---|
| `lab/src/` | The lab, in Rattle's Rust dialect: `dsl`, `spec`, `interp`, `compiler` (DSL → Rattle), `checker` (DSL → AnTT), `legacy`, `catalog`, `random`, `witness`, `tiers`, `verdicts`, `report` |
| `generate/` | Writes `generated/`: the AnTT reference crates, the promise theorems, the contracted compiler outputs, and the plain outputs to run |
| `experiment/` | Runs the tiers and writes `RESULTS.md` and `results.json` |
| `run.sh` | Generate, check every theorem and contract, run the experiment |
| `Dockerfile` | The toolchain: x86-64 Ubuntu, Rust, Bazel, and a script that bootstraps Rattle at a pinned commit |

## Run it

Rattle has no binary release. Its README estimates four to six hours to bootstrap the compiler on 12 x86 cores with 32 GiB. This edition's results were produced on an Apple M4 Max, with Docker emulating x86 on 16 CPUs and 48 GiB, where the bootstrap took about three hours. It needs about 10 GB of Docker disk. Once Rattle is built, `run.sh` takes a few minutes.

```bash
docker build --platform linux/amd64 -t proofgap-rattle rattle
docker volume create rattle-work
docker run --rm -it --platform linux/amd64 -v rattle-work:/opt/rattle -v "$PWD":/lab proofgap-rattle bootstrap
docker run --rm -it --platform linux/amd64 -v rattle-work:/opt/rattle -v "$PWD":/lab proofgap-rattle /lab/rattle/run.sh
```

The AnTT checker alone builds in about 15 minutes (`cargo build --release -p antt` in Rattle's `antt/` folder), and the proof tier needs nothing else: each `generated/proofs/*` folder is a plain AnTT project, checked with `antt check --no-cache src`.
