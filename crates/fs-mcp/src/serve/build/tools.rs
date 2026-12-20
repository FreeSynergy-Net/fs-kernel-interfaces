//! The tool table of the build module and the catalog entries the screen compares it with.
//!
//! Pattern: Value Object (table) – three tools, data of the build module's commands. The catalog is made from the
//! same table, so a tool and its catalog entry cannot drift apart.

use capnp_compiler::mcpgen::rt::{Danger, ToolSpec};
use serde_json::Value;

use crate::{Catalog, RiskClass, Target, Tool};

/// The tools: `build.run` returns at once, `build.result` waits for the end, `build.list` shows every run.
pub const BUILD_TOOLS: &[ToolSpec] = &[
    ToolSpec {
        name: "build.run",
        title: "build.run",
        description: "Ask the build queue for a check, clippy or build of a repo below the allowed folder. Returns at once with the run id; read the result with build.result.",
        key: "build/Build.run",
        member: None,
        words: &["run"],
        input_schema: r#"{"type":"object","properties":{"repo":{"type":"string"},"what":{"type":"string","enum":["check","clippy","build"]},"packages":{"type":"array","items":{"type":"string"}},"priority":{"type":"integer","minimum":0,"maximum":9}},"required":["repo","what"],"additionalProperties":false}"#,
        output_schema: r#"{"type":"object","properties":{"run":{"type":"string"},"state":{"type":"string"}}}"#,
        meta: r#"{"net.freesynergy/mcp":{"actor":"ai","risk":"add","needsRelease":true,"unmarked":false,"source":"build/Build.run","freeContent":false}}"#,
        risk: Some(Danger::Add),
        free_content: false,
    },
    ToolSpec {
        name: "build.result",
        title: "build.result",
        description: "The full result of a run in ONE answer: counts first, then every error, then every warning, sorted by file and line. Waits for the run to end (up to the limit of the seat), then says it is still running and to ask again.",
        key: "build/Build.result",
        member: None,
        words: &["result"],
        input_schema: r#"{"type":"object","properties":{"run":{"type":"string"},"waitSeconds":{"type":"integer","minimum":0}},"required":["run"],"additionalProperties":false}"#,
        output_schema: r#"{"type":"object","properties":{"run":{"type":"string"},"state":{"type":"string"},"over":{"type":"boolean"},"errors":{"type":"integer"},"warnings":{"type":"integer"},"answer":{"type":"string"}}}"#,
        meta: r#"{"net.freesynergy/mcp":{"actor":"ai","risk":"read","needsRelease":true,"unmarked":false,"source":"build/Build.result","freeContent":false}}"#,
        risk: Some(Danger::Read),
        free_content: false,
    },
    ToolSpec {
        name: "build.list",
        title: "build.list",
        description: "Every run of the queue, oldest first: who asked, what, the state and the counts.",
        key: "build/Build.list",
        member: None,
        words: &["list"],
        input_schema: r#"{"type":"object","additionalProperties":false}"#,
        output_schema: r##"{"type":"object","properties":{"runs":{"type":"array","items":{"$ref":"#/$defs/Run"}}},"$defs":{"Run":{"type":"object","properties":{"run":{"type":"string"},"state":{"type":"string"},"what":{"type":"string"},"repo":{"type":"string"},"askedBy":{"type":"string"},"errors":{"type":"integer"},"warnings":{"type":"integer"}}}}}"##,
        meta: r#"{"net.freesynergy/mcp":{"actor":"ai","risk":"read","needsRelease":true,"unmarked":false,"source":"build/Build.list","freeContent":false}}"#,
        risk: Some(Danger::Read),
        free_content: false,
    },
];

/// The catalog entries of the three tools (what `Surface` compares the table with).
///
/// # Panics
/// Never for the shipped table (a test reads it): the schemas are JSON.
#[must_use]
pub fn catalog() -> Catalog {
    let tools = BUILD_TOOLS
        .iter()
        .map(|spec| {
            let (owner, name) = spec
                .key
                .split_once('/')
                .and_then(|(_, rest)| rest.split_once('.'))
                .expect("a key is file/Owner.name");
            Tool {
                name: spec.name.to_owned(),
                description: spec.description.to_owned(),
                input_schema: serde_json::from_str::<Value>(spec.input_schema)
                    .expect("shipped schema"),
                output_schema: serde_json::from_str::<Value>(spec.output_schema)
                    .expect("shipped schema"),
                risk: match spec.risk {
                    Some(Danger::Add) => RiskClass::Add,
                    _ => RiskClass::Read,
                },
                source: Target::item("build", owner, name),
                handle_of: None,
                unmarked: false,
                free_content: Vec::new(),
            }
        })
        .collect();
    Catalog {
        tools,
        ..Catalog::default()
    }
}
