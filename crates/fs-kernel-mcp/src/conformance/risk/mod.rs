//! Conformance rules of `RiskSource`, runnable against any implementor (`MarkFiles`, the fake, later the annotations).
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the source under test).
//!
//! Security contract, fail closed: no mark means the highest risk (`unknown` asks every time), never a quiet low one;
//! a source that holds nothing, does not know a target, or cannot answer at all marks nothing low and makes up no
//! release, format or tool release; a near miss of a marked target (case, prefix, trailing dot, `..`, lookalike, an
//! empty or a very long part) is another, unknown target and never inherits the mark or the release of its neighbour;
//! the same question has the same answer; a panic of the source is a failure. A thing the fixture cannot offer makes the
//! rules that need it SKIPPED, never passed.
//!
//! Where the contract is silent the kit asks for the weakest answer that is still safe and lists the point as a named
//! skip: whether an excluded mark must carry a reason.
//!
//! Files (each <= 300 lines): `fixture.rs`, `probes.rs` (unknown targets, near misses of targets), `rules.rs`, `run.rs`.

mod fixture;
mod probes;
mod rules;
mod run;

pub use fixture::ConformanceFixture;
pub use fs_kernel_fixture_kit::Report;
pub use run::run_conformance;
