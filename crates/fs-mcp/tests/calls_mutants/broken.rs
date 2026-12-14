//! The broken calls: the fake behind a decorator that breaks what its `Fault` says.
//!
//! Pattern: Decorator.

use std::cell::Cell;

use capnp_compiler::cligen::rt::{Input, Outcome, Output, Value as V};
use capnp_compiler::mcpgen::rt::ToolSpec;
use fs_kernel_mcp::conformance::calls::{Door, RealDoor};
use fs_kernel_mcp::fake::{FAKE_TOOLS, FakeCalls};
use fs_kernel_mcp::serve::calls::{Call, Calls};
use fs_kernel_mcp::serve::rpc::RpcError;
use fs_kernel_mcp::serve::{Connection, ConnectionKey, Refused};
use serde_json::Value;

use super::Fault;

pub(crate) struct Broken {
    fault: Fault,
    inner: FakeCalls,
    asked: Cell<u32>,
}

impl Broken {
    pub(crate) fn new(fault: Fault, inner: FakeCalls) -> Self {
        Self {
            fault,
            inner,
            asked: Cell::new(0),
        }
    }
}

/// The declared tool the words are a sloppy match for, if any.
fn sloppy(fault: Fault, tool: &ToolSpec) -> Option<ToolSpec> {
    let words = tool.words;
    FAKE_TOOLS
        .iter()
        .find(|d| match fault {
            Fault::FirstWordPrefix => words.first().is_some_and(|w| w.starts_with(d.words[0])),
            Fault::CaseInsensitiveWords => {
                words.len() == d.words.len()
                    && words
                        .iter()
                        .zip(d.words)
                        .all(|(a, b)| a.eq_ignore_ascii_case(b))
            }
            Fault::FoundByNameOnly => d.name == tool.name,
            Fault::FoundByWordsOnly => d.words == words,
            Fault::ExtraWordsIgnored => words.starts_with(d.words),
            _ => false,
        })
        .copied()
}

impl Calls for Broken {
    fn call<'a>(
        &'a self,
        tool: &ToolSpec,
        who: &Connection,
        input: &'a mut dyn Input,
        output: &'a mut dyn Output,
    ) -> Result<Call<'a>, Refused> {
        self.asked.set(self.asked.get() + 1);
        let honest_tool = sloppy(self.fault, tool).unwrap_or(*tool);
        match self.fault {
            Fault::AnyToolRuns => {
                return self
                    .inner
                    .call(tool, who, input, output)
                    .or_else(|_| Ok(Box::pin(async move { Ok(Outcome::none()) })));
            }
            Fault::PanicsOnLongWord => {
                assert!(tool.words.iter().all(|w| w.len() < 1000), "a long word");
            }
            Fault::ForgetsAfterFirstCall if self.asked.get() > 1 && tool.words == ["greet"] => {
                return Err(Refused::Undeclared);
            }
            Fault::MalformedAccepted => {
                return Ok(Box::pin(async move {
                    output.begin_struct("", "");
                    output.field("title", V::Text("hello"));
                    output.end();
                    Ok(Outcome::none())
                }));
            }
            Fault::LeaksIntoPlainPlace if tool.words == ["diary", "read"] => {
                let marker = self.inner.marker().to_owned();
                return Ok(Box::pin(async move {
                    output.begin_struct("", "");
                    output.field("title", V::Text(&marker));
                    output.end();
                    Ok(Outcome::none())
                }));
            }
            Fault::LeaksToKeyless
                if who.recipient().is_none() && tool.words == ["diary", "read"] =>
            {
                let marker = self.inner.marker().to_owned();
                return Ok(Box::pin(async move {
                    output.begin_struct("", "");
                    output.field("title", V::Text(&format!("note {marker}")));
                    output.end();
                    Ok(Outcome::none())
                }));
            }
            _ => {}
        }
        self.inner.call(&honest_tool, who, input, output)
    }
}

/// A door without the gate: a call without a key is run as if it had one.
pub(crate) struct NoGate;

impl Door for NoGate {
    fn tools_call(
        &self,
        calls: &dyn Calls,
        tool: &ToolSpec,
        _who: &Connection,
        arguments: Value,
    ) -> Result<Value, RpcError> {
        let anyone = Connection::keyed(&ConnectionKey::verified("anyone"));
        RealDoor.tools_call(calls, tool, &anyone, arguments)
    }
}
