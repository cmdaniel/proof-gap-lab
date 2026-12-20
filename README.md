# proof-gap-lab

A small, runnable experiment on where formal verification stops and tests have to take over. It plants seven bugs in a payments function and measures which ones a proof catches, which ones it cannot see, and which tests close the gap.

The same experiment is built three times, so that no conclusion depends on one language or one checker:

- **Python** and **Rust**, with the Z3 solver as the proof checker;
- **[Rattle](rattle/README.md)**, Anthropic's verified systems language, with its proof assistant AnTT as the checker, plus a fifth tier that proves the *compiled* code correct.

A comparison script checks that the three editions reach the same conclusions.

> **Educational experiment, not production software.** Nothing here is affiliated with or endorsed by the Bend, Z3, Hypothesis, proptest, Rattle or AnTT projects. Bend 2 is the motivating example, not the subject: this lab does not run or audit Bend. See [Limits](#limits) and [Conditions of use](#conditions-of-use).

It tests two claims:

1. **The compiler verification gap.** In proof languages such as Bend 2, the proof-checking core can be trustworthy while the compiler that turns source into an executable is not. A proof about the source is not a proof about the binary. And a proof language only covers code written in it, so existing TypeScript, Python or Rust services are outside its reach.
2. **Verification is the top tier, not a replacement.** Formal proof gives certainty about the core promises across *every* input, which path-based tests cannot reach. But it only proves what you wrote down, about the code it can see. Conventional tests still do work that proofs cannot.

## At a glance

| | Python edition | Rust edition | Rattle edition |
|---|---|---|---|
| Folder | [`python/`](python/) | [`rust/`](rust/) | [`rattle/`](rattle/README.md) |
| Proof checker | Z3 | Z3 | AnTT, Rattle's proof assistant |
| The executable is built by | `exec` of generated Python | `rustc` and LLVM | the Rattle compiler |
| Tiers | unit, property, proof, conformance | the same four | the same four, plus **compiled proof** |
| Full results | [python/RESULTS.md](python/RESULTS.md) | [rust/RESULTS.md](rust/RESULTS.md) | [rattle/RESULTS.md](rattle/RESULTS.md) |

What the three editions found:

1. **They agree.** All three reach the same verdict on every unit, proof and conformance check: 27 of 27 cells. Only one random-testing cell differs, because each edition uses a different random search.
2. **A proof finds what testing cannot.** A rounding bug that hits only payments of £1m or more, and only at one balance each, was missed by 100,000 property tests and 1 billion random samples. Z3 and AnTT both refute the promise it breaks, with a concrete counterexample.
3. **A proof of the source says nothing about the binary.** In every edition, two planted compiler bugs pass the proof of the source. In Python and Rust, only tests catch them.
4. **Rattle closes that gap.** Its compiled-proof tier proved the five correctly compiled versions equal to their source, for every input, down to its model of x86 code, and refused to build both miscompiled ones.
5. **Some gaps stay open in every edition.** Hand-written legacy code is outside every proof: only conformance testing catches its bug. And a fee paid to the wrong party breaks no written promise, so only a plain business test catches it.

The detail is in [Results](#results), and the side-by-side numbers in [COMPARISON.md](COMPARISON.md).

## What is formal verification?

**Formal verification means using mathematics, checked by a machine, to show that a program meets a precise specification for every possible input, not just the inputs someone thought to try.**

A test asks: *"For this input, is the output right?"* A proof asks: *"Is there any input at all for which the output is wrong?"* If the answer is a machine-checked "no", the property holds everywhere.

It always has three parts:

| Part | What it is | In this lab |
|---|---|---|
| **Specification** | Precise statements of what must always be true | The five core promises, e.g. *the payer is never overdrawn*: `new_src ≥ 0` |
| **Model of the code** | The program in a form a machine can reason about | The transfer written in the lab's small DSL |
| **Checker** | A tool that either proves the specification or produces a counterexample | The Z3 SMT solver (Python, Rust) or the AnTT proof assistant (Rattle) |

Here is the difference in scale. The transfer takes three numbers, each ranging up to £10bn in pence: about 2 × 10³⁶ possible inputs. A thousand random tests check a thousand of them. A checker such as Z3 or AnTT does not enumerate inputs at all. It reasons symbolically about all of them at once, and answers in milliseconds to seconds with one of three results:

- **Proved:** no input in the whole range breaks the promise.
- **Counterexample:** a concrete input that breaks it, e.g. `src=100250399, amount=100000399` leaves the payer at −1p.
- **Unknown:** the solver gave up within its time limit. That is not a pass.

There are several families of tools. They include SMT solvers such as Z3 (used in the Python and Rust editions), proof assistants such as Lean, Rocq and AnTT (used in the Rattle edition), model checkers, and languages whose type checker is a proof checker, such as Bend 2 and Rattle. They all share the same promise and the same limit: **certainty about exactly what was specified, for exactly the code the checker saw**. The rest of this lab is about that limit.

## Why it matters for GenAI workflows

Generative AI changes the economics of writing code. A model can produce a plausible-looking function in seconds, but plausible is not correct, and the bottleneck moves from *writing* code to *trusting* it. Formal verification is one of the few ways to build that trust without a human reading every line:

- **An independent judge.** A test suite written by the same model that wrote the code can share its blind spots: it tends to check what the code *does*, not what it *should* do. A proof checker does not care how the code was produced or how convincing it looks. It accepts or rejects. That is the idea behind proof-oriented languages like Bend 2, which describes itself as blocking AI mistakes via proof.
- **Rare-path bugs are exactly what models produce.** Generated code tends to handle the common case well. Its mistakes hide in edge cases and special branches, such as the ≥ £1m path in this lab, which neither the example tests, 100,000 property tests nor 1 billion random samples found. A proof covers those paths by construction.
- **Precise feedback for agents.** A failed proof returns a concrete counterexample, not a vague "test failed". An agent can feed `(src=100250399, amount=100000399) → overdraft` straight back into its next attempt and repair loop, until the checker accepts.
- **A stable gate for unstable generators.** Model outputs change between runs and between model versions. The specification and the checker don't, so regenerated code is held to the same bar every time.
- **Humans move up a level.** Reviewing five short promises is far easier than reviewing every generated line. People own the intent, and the machine checks the implementation against it.
- **Evidence for regulated settings.** A proof plus its specification is an auditable artifact, which matters in finance, healthcare and safety.

This lab's results also show where GenAI makes the gaps *more* dangerous, not less:

| GenAI risk | What the lab shows |
|---|---|
| The model writes, or quietly weakens, the specification | *fee paid to payee* is fully proved and still wrong. If the same model writes the promises and the code, the proof can certify the wrong behaviour. **Humans must own the spec**, and example tests must capture intent. |
| Generated code goes into mainstream languages that cannot be proved | The *legacy* services. Most generated Python, TypeScript or Rust sits outside any proof, so test it against the proved spec (conformance). |
| Generated code goes through compilers, code generators and glue | The two *compiler* bugs pass the proof of the source in every edition. Whatever sits between the proof and the running code needs its own tests, or, as in the Rattle edition, its own proof. |
| Fast generation tempts teams to skip slower checks | Here the proof takes about 4 ms, and all four tiers together take 0.2 s in Rust or 3.5 s in Python. Skipping any layer saves almost nothing, and each one catches bugs the others miss. |

A workflow that puts these together looks like this:

```
 human: intent + core promises (the spec)
                  │
                  ▼
       model generates the code  ◄──────────────┐
                  │                              │
                  ▼                              │
       checker (Z3, AnTT): proved? ─ no ─ counterexample
                  │ yes
                  ▼
   conformance + property + example tests on the code that actually runs
                  │
                  ▼
                ship
```

> **Note:** this lab contains no language model. It isolates the verification half of that loop, the checker, the gap and the tests around it, so each part can be measured on its own.

## The business problem

Teams that handle money, safety or regulated data are starting to adopt formal verification, often alongside AI-generated code and proof-oriented languages such as Bend 2. That raises a practical question for engineering and risk leads:

> **If a critical rule is mathematically proved, which tests can we drop, and which failures can still reach customers?**

There are two ways to get this wrong:

- **Over-trusting the proof.** "It's proved, ship it", even though the proof never saw the compiler, the hand-written legacy service that actually runs in production, or a business rule that nobody wrote down as a promise.
- **Under-using the proof.** Relying on example and random tests for rules where a single rare failure is a reportable incident, even though tests can never cover every input.

In payments, a defect that creates 1p, overdraws one account or misroutes one fee is small on its own. At scale it becomes a reconciliation break, a revenue leak or a conduct issue. The decision this lab supports is **which assurance activity to rely on for which kind of defect, what each one costs, and whether choosing a faster language changes the answer.**

## The use case under test

A ledger **transfer** service, the kind of small, critical core found in every payments platform:

- It moves `amount` pence from a payer to a payee.
- It charges a **25 basis point fee** (0.25%), rounded **up** to the next penny, which goes to the bank.
- It rejects transfers with a non-positive amount, or where the payer cannot cover amount plus fee. A rejected transfer changes nothing.

For example, a £100 transfer from a £500 balance leaves the payer with £399.75, credits the payee £100 and collects 25p for the bank.

The rules split into two groups, and the split matters:

| Kind of rule | Rules | How it is checked |
|---|---|---|
| **Core promises** (written down and proved) | money is conserved · the payer is never overdrawn · the fee is never negative · the payee is never debited · an invalid amount changes nothing | proof (Z3 or AnTT) over every input up to £10bn |
| **Business intent** (true, but not written as a promise) | the bank, not the payee, receives the fee · fees round up, not down · a customer can spend their entire balance | only example tests and conformance can see these |

In every edition, the code exists in three forms, as it does in most organisations: the **specification** that gets proved, the **compiled executable** produced from it by an unverified compiler, and an **existing hand-written service** that implements the same rule without any proof.

Seven realistic defects are injected, each modelled on a familiar kind of production incident:

| Injected defect | Where | Real-world analogue | Business impact |
|---|---|---|---|
| fee not debited | spec | a refactor drops part of a debit | money created; ledger does not reconcile |
| fee helper drift | spec | affordability check and debit use two different fee helpers | customers overdrawn by 1p |
| fee helper drift, ≥ £1m only | spec | the same drift, but only on the high-value payments path | rare overdrafts on the largest customers; very hard to find by testing |
| fee paid to payee | spec | the fee is credited to the wrong party | revenue loss, yet every stated promise still holds |
| compiler: associativity | compiler | a toolchain or code-generator change | balances computed wrongly for every paid transfer |
| compiler: ceil template | compiler | a rounding regression in generated code | systematic 1p undercharge, invisible to safety checks |
| legacy: strict check | legacy | `<` instead of `<=` in a hand-written service | customers cannot spend their full balance; complaints |

## Expected outcomes

The lab tests seven hypotheses. H1 to H5 are checked against the detection matrix in all three editions, H6 compares Python and Rust, and H7 is tested by the Rattle edition.

| # | Hypothesis | Outcome |
|---|---|---|
| H1 | A proof catches rare spec defects that example and random tests miss. | **Confirmed in all three.** Only the proof catches the ≥ £1m drift: Z3 in 4 ms, AnTT in about 1.3 s, versus a miss after 100,000 property tests and 1 billion random samples. |
| H2 | A proof of the source is blind to defects introduced by the compiler. | **Confirmed in all three.** Both compiler bugs pass the proof of the source. Conformance testing against the proved semantics catches them. |
| H3 | A proof cannot cover existing code that is not written in the proof language. | **Confirmed in all three.** The proof tiers do not apply to the legacy service. Only conformance catches its `<` bug. |
| H4 | A proof only covers the promises you wrote down. | **Confirmed in all three.** "Fee paid to payee" is fully proved, in Rattle down to the compiled code. Only a business example test catches it. |
| H5 | Conformance testing cannot catch a wrong specification. | **Confirmed in all three.** It misses every spec defect, because the executable faithfully implements the wrong spec. |
| H6 | A faster language makes testing cheaper but changes neither the cost of proof nor what a proof guarantees. | **Confirmed (Python vs Rust).** Rust tests are 60–340× faster than Python, while proof time is about 4 ms in both. |
| H7 | A proof that reaches the compiled code closes the compiler gap. | **Confirmed (Rattle).** Rattle refused to build both miscompiled versions, each with a counterexample, and proved the five correct versions equal to their source. |

**What the outcome means for a team:** no single layer is enough, and each one has a job no other layer does:

- **Proof:** certainty for the few promises where any failure is unacceptable.
- **Compiled proof, where the toolchain offers it:** turns "the binary matches the proof" from a sample into a guarantee.
- **Conformance testing:** keeps the compiled and legacy code faithful to what was proved.
- **Property testing:** cheap, broad coverage of the code that actually runs.
- **Example tests:** the only layer that captures business intent nobody formalised.

The [Results](#results) section shows the evidence for each hypothesis.

## Repository layout

```
proof-gap-lab/
├── python/                 Python lab (uv project)
│   ├── src/proofgap/       dsl, spec, checker, compiler, legacy, tiers, experiment, bench
│   ├── tests/              pytest suite pinning the results
│   ├── RESULTS.md          generated: matrix + evidence + emitted code
│   ├── results.json        generated: machine-readable results
│   └── bench.json          generated: performance numbers
├── rust/                   Rust lab (cargo crate), same modules, same experiment
│   ├── build.rs            runs the unverified DSL → Rust compiler at build time
│   ├── src/                dsl, spec, catalog, checker, compiler, legacy, tiers
│   ├── src/bin/            experiment.rs, bench.rs
│   ├── tests/lab.rs        cargo test suite pinning the results
│   └── RESULTS.md, results.json, bench.json
├── rattle/                 Rattle lab (Bazel), same experiment plus a compiled-proof tier
│   ├── lab/src/            dsl, spec, catalog, checker (DSL → AnTT), compiler, legacy, tiers
│   ├── generate/           writes the AnTT theorems and the contracted compiler outputs
│   ├── experiment/         runs the five tiers
│   ├── run.sh, Dockerfile  check everything, in an x86 container
│   └── RESULTS.md, results.json, generated/ (theorems, contracts and checker logs)
├── scripts/compare.py      cross-language check → COMPARISON.md
└── COMPARISON.md           generated: Python, Rust and Rattle, side by side
```

## The setup

All three editions build the same stack around one critical function, a ledger transfer with a 25 basis point fee.

| Real-world piece | Python | Rust | Rattle |
|---|---|---|---|
| Proof language source | [`spec.py`](python/src/proofgap/spec.py) in a tiny integer DSL ([`dsl.py`](python/src/proofgap/dsl.py)) | [`spec.rs`](rust/src/spec.rs) in the same DSL ([`dsl.rs`](rust/src/dsl.rs)) | [`spec.rs`](rattle/lab/src/spec.rs) in the same DSL ([`dsl.rs`](rattle/lab/src/dsl.rs)) |
| Verified proof-checking core | [`checker.py`](python/src/proofgap/checker.py): DSL → Z3 | [`checker.rs`](rust/src/checker.rs): DSL → Z3, building the same terms | [`checker.rs`](rattle/lab/src/checker.rs): DSL → one AnTT theorem per promise |
| Unverified compiler to executable | [`compiler.py`](python/src/proofgap/compiler.py): DSL → Python source → `exec` | [`compiler.rs`](rust/src/compiler.rs), run by [`build.rs`](rust/build.rs): DSL → Rust source → `rustc` → native code | [`compiler.rs`](rattle/lab/src/compiler.rs): DSL → Rattle source → Rattle compiler → x86-64 code |
| Proof of the compiled code | none | none | [`generate`](rattle/generate/src/main.rs) gives each compiled function a contract, and Rattle must prove it |
| Existing enterprise code | [`legacy.py`](python/src/proofgap/legacy.py): hand-written `LedgerService` | [`legacy.rs`](rust/src/legacy.rs): the same service, hand-written in Rust | [`legacy.rs`](rattle/lab/src/legacy.rs): the same service, in Rattle's Rust dialect (no contracts) |

**Core promises**, proved for all `src, dst ∈ [0, £10bn]` and `amount ∈ [−£10bn, £10bn]` in pence: money is conserved, the payer is never overdrawn, the fee is never negative, the payee is never debited, and invalid amounts change nothing.

**The tiers**, in [`tiers.py`](python/src/proofgap/tiers.py), [`tiers.rs`](rust/src/tiers.rs) and [`rattle/lab/src/tiers.rs`](rattle/lab/src/tiers.rs):

| Tier | Editions | What it checks | Oracle |
|---|---|---|---|
| unit | all three | the executable | 5 hand-written examples from the business requirements |
| property | all three | the executable | the core promises, on 1,000 random inputs: Hypothesis in Python, proptest in Rust, a seeded splitmix64 generator with shrinking in Rattle |
| proof | all three | the DSL **source** | the core promises, for **every** input: Z3 in Python and Rust, AnTT in Rattle |
| conformance | all three | the executable | exact output equality with the *proved* semantics, on boundary inputs plus 1,000 random ones. Z3 picks the boundary inputs in Python and Rust; Rattle enumerates a small grid |
| compiled proof | Rattle only | the **compiled** code | equality with the proved semantics, for **every** input, proved by Rattle down to its model of x86 code |

## Results

All three editions produce the same detection matrix, except for one property-testing cell. Each edition's full evidence and generated code are in its own `RESULTS.md` ([Python](python/RESULTS.md), [Rust](rust/RESULTS.md), [Rattle](rattle/RESULTS.md)). The side-by-side view, with every witness, is in [COMPARISON.md](COMPARISON.md).

| variant | bug lives in | unit | property | proof | conformance | compiled proof (Rattle only) |
|---|---|---|---|---|---|---|
| baseline (compiled) | - | · | · | · | · | · |
| fee not debited | source | **CAUGHT** | **CAUGHT** | **CAUGHT** | · | · |
| fee helper drift | source | · | **Python only** | **CAUGHT** | · | · |
| fee helper drift, ≥ £1m only | source | · | · | **CAUGHT** | · | · |
| fee paid to payee | source | **CAUGHT** | · | · | · | · |
| compiler: associativity | compiler | **CAUGHT** | **CAUGHT** | · | **CAUGHT** | **CAUGHT** |
| compiler: ceil template | compiler | **CAUGHT** | · | · | **CAUGHT** | **CAUGHT** |
| legacy service | legacy | · | · | n/a | · | n/a |
| legacy: strict check | legacy | · | · | n/a | **CAUGHT** | n/a |

`CAUGHT` = the tier reports a failure, in every edition unless the cell says otherwise. `·` = the tier passes and the bug gets through. `n/a` = the tier cannot be applied. The compiled-proof tier passes the source bugs on purpose: it checks that the compiled code matches the source, and for those variants it does.

In every edition, three tiers each catch a bug that no other tier catches: **proof** (both drift bugs), **conformance** (*strict check*) and **unit** (*fee paid to payee*). The compiled-proof tier catches no bug alone here, because conformance testing also found both compiler bugs. What it adds is a guarantee in place of a sample: see [section 5](#5-rattle-closes-the-compiler-gap-for-the-code-it-compiles).

### 1. The proof reaches what sampling cannot

*fee helper drift, ≥ £1m only*: on the high-value path, the affordability check uses a floor-rounded quote fee, but the debit takes the ceiling ledger fee. When the payer holds exactly `amount + fee − 1` pence, they end up at −1p. Each amount has only one balance that triggers it, and only above £1m.

- Z3 refutes `no_overdraft` in about **4 ms** in Python and in Rust, with the same counterexample: `src=100250399, amount=100000399`.
- AnTT refutes it too, in about 1.3 s including checker start-up, with a different counterexample that the lab replays: `src=100250001, amount=100000001`.
- Property testing misses it in every edition: at 100,000 inputs in Python (23 s) and Rust (0.07 s), and at 1,000 in Rattle.
- Raw random sampling in Rust tried **1 billion** inputs in 6 s and still missed. The exact chance of hitting the bug with one random input is 4.97 × 10⁻¹³, so random sampling needs about 2 × 10¹² tries on average: about 3.5 hours in Rust, or about 34 days in Python.

Speed changes how much sampling you can afford. It does not turn sampling into a guarantee. The proof is still faster than the fastest sampler by six orders of magnitude, and it also proves that every *other* input is safe.

### 2. The compiler gap is real, and the proof cannot see it

Both compiler bugs are one-character slips in an otherwise reasonable code generator. The Rust version emits real Rust that `rustc` compiles:

```rust
// correct emit                                     // assoc_bug: '-' treated as associative
let new_src = if ok { src - (amount + fee_due) } …   let new_src = if ok { src - amount + fee_due } …
```

For both bugs, the proof tier reports *all 5 promises proved* in every edition, which is true of the source. The executable is still wrong. The *ceil template* bug is the more dangerous one: every safety promise still holds at runtime (fees are just 1p low), so property tests pass too. Only exact-output checks catch it.

**Conformance testing is the bridge across the gap.** It checks that the code that runs computes what the code that was proved computes. In Python and Rust, Z3 also picks the test inputs: for every decision boundary in the spec, it generates inputs on and next to the edge. In every edition, the first such input, `(2, 0, 1)`, exposed both compiler bugs and the legacy off-by-one. Rattle has no solver and finds its boundary inputs by enumerating a small grid, but it lands on the same input.

Conformance testing is still sampling. The Rattle edition goes one step further and proves the compiled code: see section 5.

### 3. Legacy code is outside the proof's reach

The hand-written `LedgerService` cannot be proved in any edition, because it is not in the proof language. In the Rattle edition it is written in Rattle's Rust dialect, which Rattle proves memory safe but which carries no contracts, so neither proof tier applies. The *strict check* bug (`<` where `<=` was meant, so a customer can never spend their whole balance) breaks no safety promise, and the typical unit suite never tries a full-balance payment. Only conformance against the proved spec catches it.

That is the practical path for existing codebases: prove the specification, then test the existing code against it.

### 4. A proof only covers what you stated

*fee paid to payee* credits the fee to the recipient instead of the bank. Every promise is proved, and conformance passes too, because the executable faithfully implements the wrong spec. Only a plain unit test, written from what the business actually wanted ("the bank collects 25p"), fails. The result is the same in all three editions. In Rattle the compiled-proof tier passes too: the compiled code is proved equal to the source, and the source is wrong.

### 5. Rattle closes the compiler gap for the code it compiles

In the [Rattle edition](rattle/README.md), the toy compiler is still unverified, but every function it emits must carry a contract: *for every input in the domain, the result equals the proved semantics of the source*. Rattle has to prove that contract down to its model of x86 code, or refuse the build. This checks each output of the compiler, which is called translation validation, and leaves the compiler itself unverified.

| compiled version | Rattle's verdict | evidence |
|---|---|---|
| baseline, and the 4 source-bug variants | **proved** (1.8–9.5 s per build) | the executable equals the proved semantics for every input in the domain |
| compiler: associativity | **build refused** | at `(6, 3, 2)` the executable returns `(5, 5, 1)`; the proved semantics give `(3, 5, 1)` |
| compiler: ceil template | **build refused** | at `(2, 1, 2)` the executable returns `(0, 3, 0)`; the proved semantics give `(2, 1, 0)` |

The lab does not take a refused build on trust. It runs the executable at Rattle's counterexample and checks that the output really differs from the proved semantics.

Conformance testing caught the same two bugs, by sampling. The compiled proof catches them as a guarantee: it would also catch a miscompilation that triggers on a single input in the whole domain. Three things stay outside it:

- **Legacy code.** The hand-written service states no contract, so only conformance testing catches *strict check*.
- **Unstated intent.** *fee paid to payee* is proved at both levels, because the compiled code faithfully implements the wrong spec.
- **Rattle's own trusted base**: its front end, and its x86 model compared with real hardware. See [Trusted base](#trusted-base-honestly).

## Do the three editions agree?

[`scripts/compare.py`](scripts/compare.py) reads the three `results.json` files and the two `bench.json` files, writes [COMPARISON.md](COMPARISON.md), and with `--check` fails CI if the deterministic tiers disagree.

| Check | Python vs Rust | Rattle vs the other two |
|---|---|---|
| Proof checker | the same Z3 (5.4.1) in both. Python uses `z3-solver`; Rust's `z3-sys` downloads the same release (pinned in [`rust/.cargo/config.toml`](rust/.cargo/config.toml)) | AnTT, a separate checker developed independently of Z3 |
| Unit, proof and conformance verdicts | **agree on all 27 cells** | **agree on all 27 cells** |
| Property-testing verdicts | agree on 8 of 9 variants | agree with Rust on 9 of 9, and with Python on 8 of 9 |
| Promises refuted by the proof | the same 3 | the same 3 |
| Proof counterexamples | **identical**, e.g. `(100250399, 0, 100000399)` | different inputs, as expected, each replayed and confirmed, e.g. `(100250001, 0, 100000001)` |
| Conformance boundary inputs | identical, chosen by Z3 | found by enumeration, yet the same first failing input, `(2, 0, 1)` |
| Compiled transfer and legacy service, 1,000,000 identical inputs | same output checksum in both languages, and in both executables: `3e348fe7fba5dad5` | not benchmarked (emulated x86) |
| Proved semantics vs compiled code, 2,000 inputs | agree in both languages, and the checksums match across languages | proved equal for every input, by the compiled-proof tier |

The cross-check is strong because the editions were built independently from the same DSL: three compilers, three hand-written services and two unrelated proof checkers. They reach the same verdicts, and the Z3 editions return the same counterexamples.

### Where they differ, and why

Between Python and Rust:

- **Property testing: library, not language.** Hypothesis catches *fee helper drift* (all amounts) at `src=1, amount=1`, because it deliberately generates small and repeated values. For small amounts the bug triggers whenever `src == amount`. proptest samples integer ranges uniformly, so with 1,000 cases it never lands on an exact balance. A different library search strategy changed a result. That is one more reason not to treat any single sampling tier as a guarantee.
- **Shrinking.** Hypothesis shrinks failures to minimal examples like `(2, 0, 1)`. proptest stopped at `(193343556457, 0, 1)`. Both are valid witnesses, but the Python one is easier to read.
- **Integer semantics.** The proof uses mathematical integers. Python's integers are unbounded, so they match. Rust uses `i64`, so the Rust checker adds **overflow obligations**: Z3 proves that all 25 integer subterms of the spec fit in `i64` for every input in the domain. This closes one compiler gap that only exists in Rust.
- **Division.** Rust's `/` truncates toward zero, while the DSL, Python's `//` and Z3 all floor. The Rust emitter uses `div_euclid`. A naive port that emitted `/` would have been a third compiler bug, and here a silent one: fee numerators are never negative for valid transfers, so no test would ever see it.
- **Where the compiler runs.** Python compiles generated source at runtime with `exec`. Rust generates source in `build.rs`, and then `rustc` compiles it. That places a second, much larger unverified compiler (`rustc` and LLVM) between the proof and the machine. It is very well tested, but not verified, which is exactly the point of claim 1.

Where the Rattle edition differs from both:

- **A proof assistant, not a solver.** Z3 searches for a counterexample. AnTT checks a proof, here produced by one tactic, `grind (integers)`, for all 35 theorems, with nothing tuned per program. When a proof fails, AnTT prints the values at which the goal does not follow. The lab replays them on the interpreter and reports a counterexample only if the promise really breaks there.
- **Property testing.** Rattle has no Hypothesis or proptest, so the edition uses its own seeded splitmix64 generator with shrinking. Like proptest, it samples uniformly and misses the all-amounts drift that Hypothesis finds.
- **Boundary inputs.** With no solver to ask, the edition enumerates a small grid near the simplest values of the domain and keeps the inputs that sit on, or next to, each decision boundary.
- **Integer semantics.** The proofs use Rattle's mathematical integers (`ℤ`), and the compiled code uses `i64`. The compiled-proof contract states that the `i64` results equal the mathematical ones for every input in the domain. The Rust edition needs separate overflow obligations for the same purpose.
- **Where the compiler runs.** The Rattle compiler's backends are proved against its model of x86 and Linux. Its front end is trusted, and so is the model.

## Performance

Python and Rust only: one run on Apple Silicon (macOS, arm64), Rust in release mode. These are medians of repeated runs. Read the ratios, not the absolute numbers. Full numbers are in [COMPARISON.md](COMPARISON.md).

The Rattle edition has no benchmark, because it ran in emulated x86 and its timings would mislead. For scale: each AnTT theorem took about 1.3 s, including starting the checker, and each compiled-proof build 2–10 s. [COMPARISON.md](COMPARISON.md) lists its time per tier.

| workload | Python | Rust | Rust advantage |
|---|---|---|---|
| compiled transfer, per call | 446 ns | 1.5 ns | ~300× |
| hand-written legacy service, per call | 600 ns | 9.5 ns | ~60× |
| property tier, 1,000 cases | 205 ms | 0.8 ms | ~270× |
| property tier, 100,000 cases | 23.1 s | 0.07 s | ~340× |
| raw random sampling | 0.7 M/s | 162 M/s | ~235× |
| Z3 oracle evaluation, per call | 98 µs | 23 µs | ~4× |
| solver boundary inputs (14 witnesses) | 7.3 ms | 5.1 ms | ~1.4× |
| prove all 5 promises | 3.7 ms | 4.0 ms | ~1× |
| whole experiment (9 variants × 4 tiers) | ~3.5 s | ~0.2 s | ~17× |

What the numbers show:

- **Testing is where the language matters.** Executing and sampling are 60–340× faster in Rust, so Rust can afford far more random and conformance testing in the same CI budget.
- **Proving is where it does not.** Both languages hand the same question to the same C++ solver, so proof time is the same (about 4 ms). The Python binding overhead is too small to see here.
- **Oracle calls are in between.** Each one crosses into Z3, so the gap shrinks to about 4×.
- **The proof's advantage does not depend on the language.** Proving or refuting all five promises takes about 4 ms. Finding the high-value bug by random sampling takes hours even at native speed.
- **Nor on the checker.** AnTT is slower than Z3 here, but seconds per theorem is still a one-off cost per change, and far below the hours that sampling would need.

## What this suggests

```
            ┌──────────────────────────┐
            │  compiled proof          │  binary == proved semantics, all inputs (Rattle)
            ├──────────────────────────┤
            │  proof     (all inputs)  │  core safety promises, about the source
            ├──────────────────────────┤
            │  conformance             │  executable == proved semantics
            ├──────────────────────────┤
            │  property  (sampled)     │  promises on the real binary
            ├──────────────────────────┤
            │  unit      (examples)    │  intent: what the business meant
            └──────────────────────────┘
```

- Prove the few promises where being wrong is unacceptable, such as conservation and no overdraft.
- Where the toolchain can prove the compiled code, as Rattle does here, do it: it turns "the binary matches the proof" from a sample into a guarantee.
- Treat everything else between the proof and the running code (compiler, runtime, machine integers, glue, legacy) as unverified. Test it against the proved semantics, using the solver to pick inputs, and discharge machine-level obligations such as overflow where you can.
- Keep example tests. They are the only tier here that encodes *intent* rather than stated properties.
- A faster language buys more testing, not certainty.

## Trusted base, honestly

Every proof relies on some code that is not verified. The useful question is how small that code is and what you test around it.

| What is trusted | Python | Rust | Rattle |
|---|---|---|---|
| The proof checker | Z3 | Z3 | AnTT |
| The translation into the checker | `to_z3` in [`checker.py`](python/src/proofgap/checker.py) | `to_z3` in [`checker.rs`](rust/src/checker.rs) | [`checker.rs`](rattle/lab/src/checker.rs): DSL → AnTT |
| The oracle for conformance tests | evaluating the Z3 terms | evaluating the Z3 terms | the interpreter, [`interp.rs`](rattle/lab/src/interp.rs) |
| Between the proof and the machine | the toy compiler, `exec` and CPython | the toy compiler, `rustc` and LLVM | for the compiled-proof tier, only Rattle's front end and its model of x86 and Linux. The toy compiler and the code generator are checked |

The editions check each other. Every counterexample a checker returns is replayed on the executable and must reproduce. Python and Rust agree on the same counterexamples and on a million outputs. Rattle reaches the same verdicts with a checker developed independently of Z3.

## Limits

- It is an analogy, not a measurement of any real proof language. The Bend 2 framing describes the general architecture of proof-carrying languages. It is not a statement about Bend 2's current compiler or its verification status, which can change between releases.
- It is a toy: one function, linear integer arithmetic (the fee rate is a constant, which keeps Z3 decidable and fast), and no floats in the spec, concurrency or I/O.
- The bugs were chosen to illustrate each layer. They are realistic, but the matrix depends on them. The unit suite is meant to be typical, and a different suite would change some cells (a "spend the whole balance" test would also catch *strict check*).
- Random testing is seeded (Hypothesis `derandomize=True`, proptest with a fixed ChaCha seed, splitmix64 seed 42 in Rattle), so results are reproducible. Other seeds or library versions may find or miss different things.
- Performance numbers come from one machine and one run. CI runners and other machines will differ, and micro-benchmarks of a 1–500 ns function are sensitive to inlining and measurement overhead.
- Results were produced with z3-solver 5.4.1 and Hypothesis 6.170.17 on Python 3.13.14, and with Rust 1.98.1, the `z3` crate 0.25 (Z3 5.4.1) and proptest 1.12. Lock files pin them: [`python/uv.lock`](python/uv.lock) and `rust/Cargo.lock`. Newer versions may change counterexamples, timings or which random inputs get tried.
- The Rattle edition was run once, at Rattle commit `3237c14` (the 17 December 2026 research preview), in an x86-64 Docker container emulated on an Apple M4 Max. Bootstrapping Rattle took about three hours there. The 35 AnTT theorems took about 1.3 s each and the 7 compiled-proof builds 2–10 s each. It has no performance benchmark, because emulated x86 timings would mislead. Rattle is a research preview, and its interfaces may change.

## Run it

```bash
# Python (needs uv, Python ≥ 3.11)
cd python
uv sync
uv run pytest -q                       # 15 tests: pins the matrix and the cross-checks
uv run python -m proofgap.experiment   # matrix → RESULTS.md, results.json (~4 s)
uv run python -m proofgap.bench        # performance → bench.json (~35 s)

# Rust (needs Rust ≥ 1.88; the first build downloads Z3 5.4.1 from GitHub releases)
cd ../rust
cargo test --release                   # 6 tests: same claims, plus i64 overflow obligations
cargo run --release --bin experiment   # matrix → RESULTS.md, results.json (~0.2 s)
cargo run --release --bin bench        # performance → bench.json (~10 s)

# Compare
cd ..
python3 scripts/compare.py             # → COMPARISON.md
python3 scripts/compare.py --check     # exit 1 if deterministic tiers disagree

# Rattle (needs Docker; Rattle has no binary release, so the first command
# bootstraps it from source, which takes hours: see rattle/README.md)
docker build --platform linux/amd64 -t proofgap-rattle rattle
docker volume create rattle-work
docker run --rm -it --platform linux/amd64 -v rattle-work:/opt/rattle -v "$PWD":/lab proofgap-rattle bootstrap
docker run --rm -it --platform linux/amd64 -v rattle-work:/opt/rattle -v "$PWD":/lab proofgap-rattle /lab/rattle/run.sh
```

The Rattle edition's `RESULTS.md` and `results.json` are committed, so `compare.py` works without building Rattle.

CI ([`.github/workflows/test.yml`](.github/workflows/test.yml)) runs the Python and Rust test suites and experiments on every push, then runs `compare.py --check` against their fresh results and the committed Rattle results.

## Other approaches to the same problem

This lab measures three gaps: a proof covers the **source, not the binary**; a proof language covers **only code written in it**; and a proof covers **only what was stated**. None of them is new. Research and industry have worked on each for decades, and the main approaches are below. The descriptions were checked on **20 December 2026**. The tools change quickly, so check each project before relying on a claim here.

### Gap 1: the proof is about the source, not the binary

There are three ways to close this gap: prove the compiler, check each of its outputs, or test it hard.

**Verified compilers** prove once that compilation preserves meaning, so a proof about the source carries over to the machine code.

- [CompCert](https://compcert.org) is a C compiler proved correct in Coq/Rocq, from its C semantics down to assembly, and is sold by AbsInt for safety-critical work. Random differential testing with Csmith found 79 bugs in GCC and 202 in LLVM, but none in CompCert's verified parts. The wrong-code bugs it did find were in CompCert's unverified front end ([Yang et al., PLDI 2011](https://www-old.cs.utah.edu/~regehr/papers/pldi11-preprint.pdf)). A later study of CompCert's trusted base found the remaining risk in its unverified parts and in its model of assembly and the ABI ([Monniaux & Boldo, 2022](https://arxiv.org/abs/2201.10280)). That is the "trusted front end, trusted machine model" boundary that Rattle has too.
- [CakeML](https://cakeml.org) is a dialect of ML with a compiler verified in HOL4 down to machine code. The compiler compiles itself, so the verified binary is the compiler.
- [CertiCoq](https://github.com/CertiCoq/certicoq) compiles Coq programs to C with a proof, then hands the result to CompCert, so a Coq proof can reach machine code.
- [Jasmin](https://github.com/jasmin-lang/jasmin) is a language for high-assurance cryptography whose compiler to assembly is verified in Coq. Later work extends the proofs to keeping code constant-time, and the libjade library is written in it. [Bedrock2](https://github.com/mit-plv/bedrock2) does the same for small embedded programs compiled to RISC-V.
- [Rattle](https://github.com/anthropics/rattle) (Anthropic, December 2026 research preview) is the newest entry, and [this lab's third edition](rattle/README.md) uses it. It is a Rust-like systems language whose backends are proved against a formal model of x86 and Linux. Its front end is trusted, because the surface language has no formal semantics yet.

**Translation validation** leaves the compiler unverified and checks each compilation instead: was this output a correct translation of this input? The idea goes back to [Pnueli, Siegel and Singerman (1998)](https://doi.org/10.1007/BFb0054170) and [Necula (2000)](https://doi.org/10.1145/349299.349314).

- [seL4](https://sel4.systems), the verified operating-system kernel, proves its C code in Isabelle/HOL. It then checks that the binary GCC produced matches the C semantics ([Sewell, Myreen & Klein, PLDI 2013](https://doi.org/10.1145/2491956.2462183)), so GCC does not have to be trusted for those builds.
- [Alive2](https://github.com/AliveToolkit/alive2) uses Z3 to check LLVM's optimisations one function at a time, and has found many miscompilation bugs in LLVM.
- This lab's Rattle edition adds a tier of this kind, `compiled proof`. The toy compiler stays unverified, but each function it emits carries a contract saying it equals the proved semantics of its source. Rattle must prove that contract down to the x86 code, or refuse the build.

**Testing the compiler** offers no proof, but it is cheap and it finds real bugs. [Csmith](https://github.com/csmith-project/csmith) and [YARPGen](https://github.com/intel/yarpgen) generate random programs and compare compilers' outputs, which is differential testing. This lab's conformance tier applies the same idea to one function: it compares the executable with the proved semantics.

### Gap 2: the proof language covers only code written in it

The other way round is to bring proofs to the languages that existing services are already written in. These tools verify **source code in a mainstream language**. Each closes gap 2 for that language, but it trusts the ordinary compiler, so gap 1 stays open.

| Language | Tools | How they prove | What they still trust |
|---|---|---|---|
| Rust | [Verus](https://github.com/verus-lang/verus) (SMT, from Microsoft Research and others), [Creusot](https://github.com/creusot-rs/creusot) (Why3), [Prusti](https://github.com/viperproject/prusti-dev) (Viper) | contracts and proofs on Rust source | rustc and LLVM |
| Rust | [Aeneas](https://github.com/AeneasVerif/aeneas) | translates Rust's MIR into a pure model in Lean (and other provers), then proves things about that model | the translation, rustc and LLVM |
| Rust | [Kani](https://github.com/model-checking/kani) (AWS) | bounded model checking with CBMC: a check of all inputs, up to a loop bound | the bound, rustc and LLVM |
| C | [Frama-C](https://frama-c.com) (WP), [VST](https://vst.cs.princeton.edu) (Coq), [CBMC](https://github.com/diffblue/cbmc) | contracts on C, or bounded model checking | the C compiler, unless it is CompCert (VST proofs carry over to CompCert's output) |
| Ada | [SPARK](https://www.adacore.com/about-spark) (GNATprove) | contracts on a subset of Ada, proved by SMT solvers | the Ada compiler |
| Python | [CrossHair](https://github.com/pschanely/CrossHair) (symbolic execution with Z3), [Nagini](https://github.com/marcoeilers/nagini) (Viper) | contracts on type-annotated Python | CPython |

Industrial use is growing. Microsoft is verifying Rust cryptography in its SymCrypt library through a Charon → Aeneas → Lean pipeline, and reports using AI agents for some of the proof work ([Microsoft Research, July 2026](https://www.microsoft.com/en-us/research/blog/verifying-rust-cryptography-in-symcrypt-from-standards-to-code/)). That is the agent-written-proofs workflow that Rattle and AnTT are designed for.

Some projects take a third route: **generate mainstream code from proofs**. [HACL\*](https://github.com/hacl-star/hacl-star) writes cryptography in F\* and Low\*, then extracts it to readable C with KaRaMeL. Its code ships in Firefox, the Linux kernel and CPython. [Fiat Cryptography](https://github.com/mit-plv/fiat-crypto) generates proved field arithmetic as C, Rust or Go, and is used in BoringSSL. In both, the proof covers the generated source, and the C or Rust compiler is still trusted. That is the setup of this lab's Python and Rust editions.

General proof-oriented languages have the same split. [Dafny](https://dafny.org) compiles verified programs to C#, Java, JavaScript, Go and Python, and [Lean 4](https://lean-lang.org) compiles through C. In both, the proof checker is small and well tested, but the code generator is not verified. That is the gap that Bend 2 motivates in this lab.

### Gap 3: a proof covers only what was stated

No tool closes this gap, because only people can decide what the system should do. The mitigations are those that this lab measures:

- **Example-based tests written from requirements.** In the lab, only these catch *fee paid to payee*, a bug that keeps every stated promise.
- **Reviewing and testing the specification itself.** For example, check that it rejects known-bad behaviour, or mutate the code and check that a proof fails.
- **Specifications as executable reference implementations.** seL4 and Rattle's exprc demo use an interpreter as the specification, which can itself be tested.

Rattle's guidance makes the same point: a contract can be too weak and still prove, so break the code on purpose and check that the build refuses it.

### Where this lab sits

| | Proof about the source | Proof reaches the binary | Code outside the proof language | Unstated intent |
|---|---|---|---|---|
| Python and Rust editions (Z3) | yes | no: conformance tests only | conformance tests only | unit tests only |
| Rattle edition (AnTT) | yes | yes, by translation validation (`compiled proof`), down to Rattle's x86 model | conformance tests only (Rust-dialect code states no contract) | unit tests only |
| A verified compiler (CompCert, CakeML) | yes | yes, proved once for all programs | no | no |
| Source verifiers for mainstream languages (Verus, Kani, SPARK, Frama-C) | yes, in that language | no: the ordinary compiler is trusted | yes, if the code is in that language | no |

No single tool covers every column. That is the lab's second claim: formal proof is the top tier of a testing strategy, not a replacement for it.

## References

These links and descriptions were checked on **23 November 2026**. Projects move, rename and change their claims, so treat this list as a snapshot and check the source before relying on it.

- Bend 2: [github.com/bendlang/bend](https://github.com/bendlang/bend) · [bend-lang.com](https://bend-lang.com). Describes itself as "a fast language that blocks AI mistakes via proof". The original Bend 1 lives at [github.com/HigherOrderCO/Bend](https://github.com/HigherOrderCO/Bend).
- Z3 theorem prover: [github.com/Z3Prover/z3](https://github.com/Z3Prover/z3) · [Z3 guide](https://microsoft.github.io/z3guide/)
- Z3 Rust bindings: [github.com/prove-rs/z3.rs](https://github.com/prove-rs/z3.rs) · [docs.rs/z3](https://docs.rs/z3/0.25.0/z3/)
- Hypothesis (property-based testing for Python): [github.com/HypothesisWorks/hypothesis](https://github.com/HypothesisWorks/hypothesis) · [docs](https://hypothesis.readthedocs.io/)
- proptest (property-based testing for Rust): [github.com/proptest-rs/proptest](https://github.com/proptest-rs/proptest)
- Rattle (verified systems language) and AnTT (its proof assistant): [github.com/anthropics/rattle](https://github.com/anthropics/rattle), checked on 20 December 2026. Its README states the motivation: formal verification as a critical technology for correct and secure software "when LLMs write most code".
- uv (Python project manager used to run the Python lab): [github.com/astral-sh/uv](https://github.com/astral-sh/uv)

## Conditions of use

- Licensed under the [MIT License](LICENSE). The software is provided "as is", without warranty of any kind.
- For learning and discussion only. The ledger, fee rule and bugs are synthetic. They do not describe any real bank, product or incident, and they are not financial, legal or compliance advice.
- Do not treat a passing run of this lab as evidence that any real system is correct. The point of the experiment is that a proof covers only the promises you stated, about the code the checker can see.
- Performance figures are illustrative measurements from one machine, not a general benchmark of Python or Rust.
- Third-party names (Bend, Z3, Hypothesis, proptest, uv, Rust, Rattle, AnTT) belong to their owners. They are used here only to identify those projects.
