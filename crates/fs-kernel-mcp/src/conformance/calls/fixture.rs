//! What an implementor of `Calls` offers to the conformance rules.
//!
//! Pattern: Adapter (the rules talk to this trait, an implementor adapts itself to it). Every hook after the first two
//! has a default that says "cannot": the rules that need it are SKIPPED, never passed.
//!
//! The contract has no clock and no seat: who asks is the `Connection` that the call gets, which the kit makes itself,
//! so the fixture extends neither hook of `fs-kernel-fixture-kit`.

use capnp_compiler::mcpgen::rt::ToolSpec;
use serde_json::{Value, json};

use fs_kernel_interfaces::module::Context;

use super::door::{Door, RealDoor};
use crate::serve::{Calls, PersonSeat};

/// A tool whose result holds a sensitive place (`x-fs-sensitive` in its output schema) and the text that stands there.
#[derive(Clone, Debug)]
pub struct SensitiveTool {
    /// The tool (it must be one of the declared tools).
    pub spec: ToolSpec,
    /// The place in the result that is sensitive, as the schema writes it (`entries.line`).
    pub path: String,
    /// The text the program writes at that place; it must be distinctive (the kit searches the output for it).
    pub marker: String,
}

/// Pattern: Adapter - The calls under test.
pub trait ConformanceFixture: Send + Sync {
    /// The calls. Every call of this method returns a new object of the same program.
    fn calls(&self) -> Box<dyn Calls>;

    /// The tools of the table this program declares: each has a command. At least one.
    fn declared(&self) -> Vec<ToolSpec>;

    /// Arguments that a declared tool takes (the default is none).
    fn arguments(&self, _tool: &ToolSpec) -> Value {
        json!({})
    }

    /// Arguments of the wrong shape for `tool` (a text where a number is expected ...). `None`: the rule is skipped.
    fn malformed_arguments(&self, _tool: &ToolSpec) -> Option<Value> {
        None
    }

    /// The path a `tools/call` takes to the calls. The default is the server's own; a fixture offers another one only to
    /// show that the rules notice a door that lets a call without a key through.
    fn door(&self) -> Box<dyn Door> {
        Box::new(RealDoor)
    }

    /// The calls as the composition of a program makes them on the connection `seat`: the program refuses a person's own seat
    /// ([`PersonSeat`]). `None`: the fixture cannot compose the program, the rules of the seat are skipped.
    fn compose(&self, _seat: &Context) -> Option<Result<Box<dyn Calls>, PersonSeat>> {
        None
    }

    /// A declared tool with a sensitive place. `None`: the rules of grants at the output are skipped.
    fn sensitive(&self) -> Option<SensitiveTool> {
        None
    }
}
