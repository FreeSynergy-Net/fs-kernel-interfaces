//! Conformance rules of `Calls`, runnable against any implementor (`TasksCalls`, the fake, the calls of a program).
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the calls under test).
//!
//! Security contract, fail closed: only a tool the program declares has a command; a look-alike (another command word, a
//! word more or less, a changed case, a trailing dot, `..`, a lookalike letter, an empty or a very long word) has none, for
//! a connection with a key and for one without; malformed arguments end in an error of the call and never in a result; a
//! sensitive place of a result is written only for a recipient with a grant for exactly that tool and place (no key, no
//! grant, a grant of another recipient, tool or place: held back); a panic of the calls is a failure. A thing the fixture
//! cannot offer makes the rules that need it SKIPPED, never passed.
//!
//! Where the contract is silent the kit asks for the weakest answer that is still safe and lists the point as a named
//! skip: whether a call may refuse a connection without a key, and whether a command is found by the words or the name.
//!
//! Files (each <= 300 lines): `fixture.rs`, `probes.rs` (look-alike tools), `rules.rs`, `run.rs`, `sensitive.rs`.

mod fixture;
mod probes;
mod rules;
mod run;
mod sensitive;

pub use fixture::{ConformanceFixture, SensitiveTool};
pub use fs_fixture_kit::Report;
pub use run::run_conformance;
