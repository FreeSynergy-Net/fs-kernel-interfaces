//! The calls objects of the kit test.
//! Pattern: Fake (test double) with switchable faults.
use capnp_compiler::cligen::rt::{Input, Outcome, Output};
use capnp_compiler::mcpgen::rt::ToolSpec;
use fs_mcp::conformance::CallsFixture;
use fs_mcp::serve::calls::Call;
use fs_mcp::serve::{Calls, Connection, TasksCalls};

use super::Fault;

fn unknown_tool() -> ToolSpec {
    ToolSpec {
        name: "kit.nothing",
        title: "nothing",
        description: "a tool of another table",
        key: "kit/Kit.nothing",
        member: None,
        words: &["kit-no-such-word"],
        input_schema: r#"{"type":"object"}"#,
        output_schema: r#"{"type":"object"}"#,
        meta: "{}",
        risk: None,
        free_content: false,
    }
}

/// A fake with an empty command code.
pub(crate) struct NoCommands {
    pub(crate) fault: Fault,
}

impl Calls for NoCommands {
    fn call<'a>(
        &'a self,
        _tool: &ToolSpec,
        _who: &Connection,
        _input: &'a mut dyn Input,
        _output: &'a mut dyn Output,
    ) -> Option<Call<'a>> {
        (self.fault == Fault::AnswersAnyTool)
            .then(|| Box::pin(async { Ok(Outcome::none()) }) as Call<'a>)
    }
}

impl CallsFixture for NoCommands {
    fn calls(&self) -> &dyn Calls {
        self
    }
    fn unknown(&self) -> ToolSpec {
        unknown_tool()
    }
}

/// The real commands of `tasks.capnp`, against a client that leads nowhere.
pub(crate) struct Tasks(pub(crate) TasksCalls);

impl CallsFixture for Tasks {
    fn calls(&self) -> &dyn Calls {
        &self.0
    }
    fn unknown(&self) -> ToolSpec {
        unknown_tool()
    }
}
