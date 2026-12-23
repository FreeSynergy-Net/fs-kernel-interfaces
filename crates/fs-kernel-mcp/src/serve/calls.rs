//! The way from a tool of the table to the command code that calls the program.
//!
//! Pattern: Strategy — [`Calls`] hides which generated file and which client a tool runs against; the server only
//! hands over the tool and the input/output. [`TasksCalls`] is the implementation for `tasks.capnp`.

use std::future::Future;
use std::pin::Pin;

use capnp_compiler::cligen::rt::{CallError, Input, Outcome, Output};
use capnp_compiler::mcpgen::rt::ToolSpec;
use fs_kernel_interfaces::tasks_capnp::tasks;

use super::access::Connection;
use super::refused::Refused;
use super::seat::BotSeat;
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

/// Calls through a reference are the calls behind it.
impl<C: Calls + ?Sized> Calls for &C {
    fn call<'a>(
        &'a self,
        tool: &ToolSpec,
        who: &Connection,
        input: &'a mut dyn Input,
        output: &'a mut dyn Output,
    ) -> Result<Call<'a>, Refused> {
        (**self).call(tool, who, input, output)
    }
}

/// The commands of `tasks.capnp` against a client of the root interface. A command is found by the name AND the command
/// words of a table entry, both.
///
/// **The client is a door connection with a bot or AI seat, never `in_person`.** `TasksCalls` does not ask who is calling: the
/// server has refused a connection without a key before (`Refused::NoKey`), and what the tool may do is decided by the door of
/// the program behind the client, once per write. That works only if the client is not a person's own connection (there the
/// door lets through whatever the person may do); the composition says so by handing in a [`BotSeat`], which it can only
/// get from the context of a connection that is not a person in person (`BotSeat::of`, refused at startup).
pub struct TasksCalls(tasks::Client);

impl TasksCalls {
    /// The commands against `client`, which the composition has checked to be a bot or AI seat (`seat` is the proof).
    #[must_use]
    pub const fn new(client: tasks::Client, _seat: BotSeat) -> Self {
        Self(client)
    }
}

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
