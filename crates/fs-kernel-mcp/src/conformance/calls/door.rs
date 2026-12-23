//! The door of the tools under test: the path from `tools/call` to `Calls::call`, and a counter in front of the calls.
//!
//! Pattern: Strategy ([`Door`] is the path a call takes; [`RealDoor`] is the server's own `tools::call`, a fixture may offer
//! another one, which is how a mutant takes the gate away) + Decorator ([`Counting`] counts how often the command is reached).

use std::cell::Cell;

use capnp_compiler::cligen::rt::{Input, Output};
use capnp_compiler::mcpgen::rt::ToolSpec;
use serde_json::{Value, json};

use crate::serve::calls::{Call, Calls};
use crate::serve::lifecycle::{Meta, ServerInfo};
use crate::serve::rpc::RpcError;
use crate::serve::tools::{Offered, call};
use crate::serve::{Connection, DenyAll, Refused};

/// Pattern: Strategy - The path a `tools/call` takes to the calls.
pub trait Door: Send + Sync {
    /// Run `tool` with `arguments` over `calls`, for the connection `who`, as the server does.
    ///
    /// # Errors
    /// The protocol error of the server.
    fn tools_call(
        &self,
        calls: &dyn Calls,
        tool: &ToolSpec,
        who: &Connection,
        arguments: Value,
    ) -> Result<Value, RpcError>;
}

/// The door of this crate: `serve::tools::call`, the one the server uses.
#[derive(Clone, Copy, Debug, Default)]
pub struct RealDoor;

impl Door for RealDoor {
    fn tools_call(
        &self,
        calls: &dyn Calls,
        tool: &ToolSpec,
        who: &Connection,
        arguments: Value,
    ) -> Result<Value, RpcError> {
        // Test equipment: the table entry is leaked on purpose (an `Offered` holds `'static` text), a few per run.
        let spec: &'static ToolSpec = Box::leak(Box::new(*tool));
        let offered = vec![
            Offered::new(spec)
                .map_err(|why| RpcError::new(crate::serve::rpc::INVALID_PARAMS, why))?,
        ];
        let info = ServerInfo {
            name: "conformance".into(),
            version: "0".into(),
        };
        let meta = Meta { client_name: None };
        let params = json!({"name": tool.name, "arguments": arguments});
        futures::executor::block_on(call(&calls, &offered, &params, &info, &meta, who, &DenyAll))
    }
}

/// The calls of the program, with a count of how often a command was started.
pub(super) struct Counting<'c> {
    inner: &'c dyn Calls,
    hits: Cell<u32>,
}

impl<'c> Counting<'c> {
    pub(super) fn new(inner: &'c dyn Calls) -> Self {
        Self {
            inner,
            hits: Cell::new(0),
        }
    }

    /// How often `Calls::call` was reached.
    pub(super) fn hits(&self) -> u32 {
        self.hits.get()
    }
}

impl Calls for Counting<'_> {
    fn call<'a>(
        &'a self,
        tool: &ToolSpec,
        who: &Connection,
        input: &'a mut dyn Input,
        output: &'a mut dyn Output,
    ) -> Result<Call<'a>, Refused> {
        self.hits.set(self.hits.get() + 1);
        self.inner.call(tool, who, input, output)
    }
}
