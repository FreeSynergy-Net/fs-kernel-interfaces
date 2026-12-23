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
//! The door of the tools: a connection without a key never reaches `Calls::call` (the refusal comes first, the server
//! refuses with `Refused::NoKey`), and the program is composed on a bot or AI seat, never on a person's own (refused at
//! startup, `BotSeat`).
//!
//! Where the contract is silent the kit asks for the weakest answer that is still safe and lists the point as a named
//! skip: whether a `Calls` of its own may refuse a connection without a key (the server does, before it).
//!
//! Files (each <= 300 lines): `fixture.rs`, `probes.rs` (look-alike tools), `door.rs` (the path of a call), `gate.rs`, `rules.rs`, `run.rs`, `sensitive.rs`.

mod door;
mod fixture;
mod gate;
mod probes;
mod rules;
mod run;
mod sensitive;

pub use door::{Door, RealDoor};
pub use fixture::{ConformanceFixture, SensitiveTool};
pub use fs_kernel_fixture_kit::Report;
pub use run::run_conformance;
