//! The conformance rules of `fs-kernel-guard-contract`, runnable against any [`Gate`](crate::Gate), and the fake that passes them.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the gate under test). Fail closed: whatever
//! is not clearly the expected answer is a failure, and a panic of the gate is a failure of the rule.
//!
//! Files: `fixture.rs` (what an implementor offers), `rules.rs` (the rules), `fake.rs` (the fake gate and its fixture).

mod door;
mod fake;
mod fixture;
mod rules;

pub use door::{
    Failing, FakeFacts, FakeFloor, FakeKindDirectory, FakeMarkSource, FakeMarkWriter, FakeRegistry,
    run_door_conformance,
};
pub use fake::{FakeGate, FakeGateFixture};
pub use fixture::GateFixture;
pub use fixture::Report;
pub use rules::run_gate_conformance;
