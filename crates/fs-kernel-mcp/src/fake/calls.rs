//! `FakeCalls`: two tools in memory, for tests of the callers and as the reference that passes every rule.
//!
//! Pattern: Fake (test double) behind `Calls`. A command is found by the name AND the whole list of its words, exactly; the program
//! writes its sensitive text only into the place its schema marks.

use capnp_compiler::cligen::rt::{Input, Outcome, Output, Value as V};
use capnp_compiler::mcpgen::rt::{Danger, ToolSpec};
use serde_json::{Value, json};

use crate::conformance::calls::{ConformanceFixture, SensitiveTool};
use crate::serve::Connection;
use crate::serve::calls::{Call, Calls};
use crate::serve::{BotSeat, PersonSeat, Refused};
use fs_kernel_interfaces::module::Context;

const GREET_OUT: &str = r#"{"type":"object","properties":{"title":{"type":"string"}}}"#;
const DIARY_OUT: &str = r#"{"type":"object","properties":{"title":{"type":"string"},"line":{"type":"string","x-fs-sensitive":true}}}"#;
const IN: &str =
    r#"{"type":"object","properties":{"name":{"type":"string"},"count":{"type":"integer"}}}"#;

const fn spec(
    name: &'static str,
    words: &'static [&'static str],
    output: &'static str,
) -> ToolSpec {
    ToolSpec {
        name,
        title: name,
        description: "a tool of the fake program",
        key: name,
        member: None,
        words,
        input_schema: IN,
        output_schema: output,
        meta: r#"{"net.freesynergy/mcp":{"actor":"ai","risk":"read"}}"#,
        risk: Some(Danger::Read),
        free_content: false,
    }
}

/// The tools of the fake program.
pub const FAKE_TOOLS: [ToolSpec; 2] = [
    spec("fake.greet", &["greet"], GREET_OUT),
    spec("fake.diary.read", &["diary", "read"], DIARY_OUT),
];

/// The program: it greets, and it reads a diary line (the sensitive text).
#[derive(Clone, Debug)]
pub struct FakeCalls {
    marker: String,
}

impl FakeCalls {
    /// A program whose diary line is `marker`.
    #[must_use]
    pub fn new(marker: &str) -> Self {
        Self {
            marker: marker.to_owned(),
        }
    }

    /// The text of the diary line.
    #[must_use]
    pub fn marker(&self) -> &str {
        &self.marker
    }
}

impl Default for FakeCalls {
    fn default() -> Self {
        Self::new("zzconf-secret-diary-line")
    }
}

impl Calls for FakeCalls {
    fn call<'a>(
        &'a self,
        tool: &ToolSpec,
        _who: &Connection,
        input: &'a mut dyn Input,
        output: &'a mut dyn Output,
    ) -> Result<Call<'a>, Refused> {
        // a declared tool as a whole: the name AND the words
        let declared = FAKE_TOOLS
            .iter()
            .find(|t| t.name == tool.name && t.words == tool.words);
        let diary = match declared.map(|t| t.words) {
            Some(["greet"]) => false,
            Some(["diary", "read"]) => true,
            _ => return Err(Refused::Undeclared),
        };
        Ok(Box::pin(async move {
            let name = input.text("name")?.unwrap_or_else(|| "world".to_owned());
            input.int("count")?;
            output.begin_struct("", "");
            output.field("title", V::Text(&format!("hello {name}")));
            if diary {
                output.field("line", V::Text(&self.marker));
            }
            output.end();
            Ok(Outcome::none())
        }))
    }
}

/// The fake as its own conformance fixture.
#[derive(Clone, Debug, Default)]
pub struct FakeCallsFixture(pub FakeCalls);

impl ConformanceFixture for FakeCallsFixture {
    fn calls(&self) -> Box<dyn Calls> {
        Box::new(self.0.clone())
    }
    fn declared(&self) -> Vec<ToolSpec> {
        FAKE_TOOLS.to_vec()
    }
    fn compose(&self, seat: &Context) -> Option<Result<Box<dyn Calls>, PersonSeat>> {
        Some(BotSeat::of(seat).map(|_| Box::new(self.0.clone()) as Box<dyn Calls>))
    }
    fn malformed_arguments(&self, _tool: &ToolSpec) -> Option<Value> {
        Some(json!({"name": 5, "count": "many"}))
    }
    fn sensitive(&self) -> Option<SensitiveTool> {
        Some(SensitiveTool {
            spec: FAKE_TOOLS[1],
            path: "line".to_owned(),
            marker: self.0.marker().to_owned(),
        })
    }
}
