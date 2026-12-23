//! The conformance rules of `fs-kernel-llm`, runnable against any [`ModelTransport`](crate::ModelTransport) and gate, and the
//! fakes that pass them.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the object under test). Fail closed: whatever is
//! not clearly the expected answer is a failure. Every rule has at least one fault (mutant) in `faults.rs` that turns it red.
//!
//! Files: `fixture.rs` (what an implementor offers), `kit_data.rs` (samples), `rules_*.rs` (the rules), `fake*.rs` (the fakes),
//! `faults.rs` (the mutants).

mod fake;
mod fake_fixture;
mod fake_gate;
mod fake_stream;
mod faults;
mod fixture;
mod kit_data;
mod rules_budget;
mod rules_guard;
mod rules_money;
mod rules_nested;
mod rules_stream;
mod rules_tools;
mod runner;
mod support;

pub use fake::{FakeTransport, RefusingTransport};
pub use fake_fixture::FakeFixture;
pub use fake_gate::ReferenceGate;
pub use faults::{Fault, GateFault};
pub use fixture::{
    GateSetup, GateUnderTest, KitClock, Observation, Part, Report, Script, ScriptedTransport,
    TransportFixture,
};
pub use kit_data::{KitCatalog, gate_setup};
pub use runner::run_transport_conformance;
