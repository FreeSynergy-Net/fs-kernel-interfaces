//! The runtime risk vocabulary of FreeSynergy: [`RiskClass`] and the [`Mark`] that carries it.
//!
//! Pattern: Value Object - `RiskClass` and `Mark` are plain values, moved here from `fs-kernel-mcp` so that a contract
//! crate (`fs-kernel-guard-contract`) can use them without the generator, the capnp compiler and the server. `fs-kernel-mcp` and
//! `fs-kernel-guard-contract` re-export both at their old paths. Std only; no logic beyond the facts of a class.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod class;
mod mark;

pub use class::RiskClass;
pub use mark::Mark;
