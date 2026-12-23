//! The API surface: no method of the port takes a gate verdict; only the group of results inside the ask goes back to the model.
//!
//! Pattern: Specification test (the signatures are compiled against and the source of the two ports is read).

use async_trait::async_trait;
use fs_kernel_llm::{
    CacheLife, ModelCatalogSource, ModelEntry, ModelTransport, ProviderKey, ToolNames,
    TransportRefusal, TurnAsk, TurnId, TurnStream, Usage,
};
use fs_kernel_types::CommandKey;
use fs_kernel_types::coded::Coded;

/// Compiles only while the traits have exactly these parameters: a new parameter (a verdict) breaks the build.
#[allow(dead_code)]
struct Pinned(ProviderKey);

impl ModelTransport for Pinned {
    fn provider(&self) -> &ProviderKey {
        &self.0
    }
    fn turn(&self, _ask: &TurnAsk) -> Box<dyn TurnStream> {
        unreachable!("never called")
    }
    fn usage(&self, _turn: &TurnId) -> Usage {
        Usage::Unknown
    }
    fn cache_life(&self, _ask: &TurnAsk) -> CacheLife {
        CacheLife::Unknown
    }
    fn tool_names(&self, keys: &[CommandKey]) -> Result<ToolNames, Coded<fs_kernel_llm::LlmCode>> {
        ToolNames::build(keys, &fs_kernel_llm::default_wire_rule)
    }
}

#[async_trait]
impl ModelCatalogSource for Pinned {
    async fn models(&self) -> Result<Vec<ModelEntry>, TransportRefusal> {
        Ok(Vec::new())
    }
}

fn source(file: &str) -> String {
    std::fs::read_to_string(format!("{}/src/{file}", env!("CARGO_MANIFEST_DIR")))
        .expect("a source file")
}

/// The text of a trait up to its end (the first line that is exactly `}`).
fn trait_text(file: &str, name: &str) -> String {
    let text = source(file);
    let start = text.find(&format!("pub trait {name}")).expect("the trait");
    let end = text[start..].find("\n}\n").expect("its end");
    text[start..start + end].to_owned()
}

#[test]
fn the_ports_name_no_verdict_type() {
    let verdicts = [
        "ToolResult",
        "ToolOutcome",
        "ToolGate",
        "ToolCatalog",
        "CallScope",
        "Audit",
        "AuditLine",
        "AuditEntry",
        "Permit",
        "ProposalId",
        "CommandFacts",
        "Allowed",
        "Verdict",
    ];
    for (file, name) in [
        ("transport.rs", "ModelTransport"),
        ("model.rs", "ModelCatalogSource"),
        ("stream.rs", "TurnStream"),
    ] {
        let body = trait_text(file, name);
        for word in verdicts {
            assert!(!body.contains(word), "{name} mentions {word}");
        }
    }
}

#[test]
fn an_event_and_the_ask_hold_no_verdict_except_the_result_group() {
    let event = source("event.rs");
    for word in [
        "ToolResult",
        "ToolOutcome",
        "AuditLine",
        "Permit",
        "ProposalId",
    ] {
        assert!(!event.contains(word), "an event mentions {word}");
    }
    let ask = source("ask.rs");
    for word in ["ToolGate", "AuditLine", "Permit", "CallScope", "ProposalId"] {
        assert!(!ask.contains(word), "the ask mentions {word}");
    }
}

#[test]
fn nothing_but_the_audit_port_takes_an_audit_line() {
    for file in [
        "transport.rs",
        "model.rs",
        "stream.rs",
        "ask.rs",
        "event.rs",
        "tool.rs",
        "collector.rs",
        "meter.rs",
    ] {
        assert!(
            !source(file).contains("AuditLine"),
            "{file} takes an audit line"
        );
    }
}
