//! proof-gap lab, Rattle edition. See the repository README and ../README.md.
//!
//! This crate is written in Rattle's Rust dialect (`.rs` files): it is the
//! lab's tooling, not the code under test, and carries no contracts. The code
//! under test is what `generate` writes: Rattle functions emitted by the
//! untrusted compiler, and AnTT definitions and theorems emitted by the
//! checker.

pub mod catalog;
pub mod checker;
pub mod compiler;
pub mod dsl;
pub mod interp;
pub mod legacy;
pub mod random;
pub mod report;
pub mod spec;
pub mod tiers;
pub mod verdicts;
pub mod witness;
