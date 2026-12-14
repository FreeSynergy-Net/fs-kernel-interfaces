//! Conformance rules of `Stage`, runnable against any engine adapter (the fake, later the Bevy adapter and the proxy).
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the stage under test).
//!
//! `run_conformance` takes a [`ConformanceFixture`]: a fresh, empty stage for every group of rules, plus the one thing the trait
//! cannot do (make the engine report a signal). `Stage` has no clock and no seat, so the fixture extends neither hook of
//! `fs-kernel-fixture-kit`; its answers are the shared `Supported`. A thing a fixture cannot offer makes the rules that need it
//! SKIPPED, never passed.
//!
//! Files (each <= 300 lines): `fixture.rs`, `cx.rs` (report, helpers), `scenes.rs` (trees), `rules_show.rs` (`show`),
//! `rules_change.rs` (`change`), `rules_report.rs` (`signals`, `anchors`).

mod cx;
mod fixture;
mod rules_change;
mod rules_report;
mod rules_show;
mod run;
mod scenes;

pub use fixture::ConformanceFixture;
pub use fs_kernel_fixture_kit::Report;
pub use run::run_conformance;
