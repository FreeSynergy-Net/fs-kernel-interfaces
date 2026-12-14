//! The way from a tool of the table to the command code that calls the program.
//!
//! Pattern: Strategy — [`Calls`] hides which generated file and which client a tool runs against; the server only
//! hands over the tool and the input/output. [`TasksCalls`] is the implementation for `tasks.capnp`.

use std::future::Future;
use std::pin::Pin;

use capnp_compiler::cligen::rt::{CallError, Input, Outcome, Output};
use capnp_compiler::mcpgen::rt::ToolSpec;
use fs_interfaces::tasks_capnp::tasks;

use super::access::Connection;
use super::refused::Refused;
use crate::tasks_mcp;

/// A call in progress.
pub type Call<'a> = Pin<Box<dyn Future<Output = Result<Outcome, CallError>> + 'a>>;

/// Pattern: Strategy - Runs the command of a tool.
pub trait Calls {
    /// Start the command of `tool` for the connection `who`; a typed [`Refused`] if there is none: `Undeclared` (the table and
    /// the command code do not belong together), `Malformed` (the entry names no command), `NoKey` (a program that refuses a
    /// connection without a key itself). `who` comes from the key of the connection, never from a label of the client.
    ///
    /// # Errors
    /// [`Refused`] says why no command was started.
    fn call<'a>(
        &'a self,
        tool: &ToolSpec,
        who: &Connection,
        input: &'a mut dyn Input,
        output: &'a mut dyn Output,
    ) -> Result<Call<'a>, Refused>;
}

/// The commands of `tasks.capnp` against a client of the root interface (a connection of the program). A command is found by
/// the name AND the command words of a table entry, both.
pub struct TasksCalls(pub tasks::Client);

impl Calls for TasksCalls {
    fn call<'a>(
        &'a self,
        tool: &ToolSpec,
        _who: &Connection,
        input: &'a mut dyn Input,
        output: &'a mut dyn Output,
    ) -> Result<Call<'a>, Refused> {
        // The tool must be an entry of the table as a whole: the name AND the words. The words alone would run the command
        // of a table entry under any name, and the name alone under any words.
        let listed = tasks_mcp::TOOLS
            .iter()
            .find(|t| t.name == tool.name && t.words == tool.words)
            .ok_or(Refused::Undeclared)?;
        let run = tasks_mcp::runner(listed).ok_or(Refused::Undeclared)?;
        Ok(run(&self.0, input, output))
    }
}
