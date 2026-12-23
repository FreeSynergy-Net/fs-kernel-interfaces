//! The tools of the build queue over MCP: `build.run`, `build.result`, `build.list`.
//!
//! Pattern: Strategy ([`BuildCalls`] is a [`super::Calls`] for the build module) over an Adapter port
//! ([`BuildPort`]: the build module implements it, this crate names no build code). The tool table is
//! data of the build module's commands, the seat is a permit profile ([`Permit`], file
//! `profiles/seat.ai.builder.toml`), the switch stays off until a human turns it on.

mod calls;
mod permit;
mod port;
mod tools;

pub use calls::BuildCalls;
pub use permit::{Permit, PermitError};
pub use port::{BuildPort, PortError, RunReport, RunSummary};
pub use tools::{BUILD_TOOLS, catalog};
