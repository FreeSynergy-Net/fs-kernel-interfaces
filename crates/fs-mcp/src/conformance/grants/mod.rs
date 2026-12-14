//! Conformance rules of `Grants`, runnable against any implementor (the fake, later the access layer of a program).
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the grants under test).
//!
//! Security contract, fail closed: nothing is allowed by default; a grant allows exactly its recipient, tool and place
//! and nothing wider (no prefix, no case folding, no trimming, no `..`, no lookalike, no normal form, nothing for an
//! empty or a very long text); a revoked grant never allows again; a panic of the object under test is a failure.
//! A thing the fixture cannot offer makes the rules that need it SKIPPED, never passed.
//!
//! Where the contract is silent the kit asks for the weakest answer that is still safe and lists the point as a
//! named skip: whether a grant for a place covers the places inside it, and what a grant made for an empty scope means.
//!
//! Files (each <= 300 lines): `fixture.rs`, `probes.rs` (the near misses), `rules.rs`, `run.rs`.

mod fixture;
mod probes;
mod rules;
mod run;

pub use fixture::{ConformanceFixture, Revocable};
pub use fs_fixture_kit::Report;
pub use run::run_conformance;
