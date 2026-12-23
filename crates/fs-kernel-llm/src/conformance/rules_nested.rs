//! Rules 21 to 23: the not-for-remote rule is asked for EVERY kind inside a result, not only the top one.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the transport under test).

use std::sync::Arc;

use fs_kernel_types::{CheckedName, KindName};

use super::fixture::{Part, Report, TransportFixture};
use super::support::{plain_ask, playing, text};
use crate::{CallId, RemoteSafety, StopReason, Text, ToolResult, ToolValue, Where};

pub(super) async fn run(report: &mut Report, fixture: &dyn TransportFixture) {
    let safe = || value("Note");
    let deep = safe().with_part(safe().with_part(safe().with_part(value("Vault"))));
    let cases = [
        (
            "row 21: a not-remote-safe part hidden inside a safe outer kind refuses the whole result",
            safe().with_part(value("Vault")),
            false,
        ),
        (
            "row 22: a not-remote-safe part deep inside nested lists refuses the whole result",
            deep,
            false,
        ),
        (
            "row 23: a kind the rule does not know inside a safe outer kind refuses the whole result (fail closed)",
            safe().with_part(value("Unlisted")),
            false,
        ),
        (
            "row 21: a result whose every kind is remote-safe is handed over",
            safe().with_part(safe()),
            true,
        ),
    ];
    for (rule, composed, expect) in cases {
        for place in [Where::Remote, Where::Local] {
            let (transport, _) = playing(
                fixture,
                "some-provider",
                place,
                vec![text("ok"), Part::Stop(StopReason::End)],
            );
            let result = ToolResult::done(CallId::new("r1").expect("id"), composed.clone());
            let ask = plain_ask()
                .with_tool_results(vec![result])
                .with_remote_rule(Arc::new(OnlyNotes));
            let mut stream = transport.turn(&ask);
            let _ = stream.next().await;
            let ran: Vec<bool> = transport
                .observed()
                .results_sent
                .iter()
                .map(|r| r.outcome().ran())
                .collect();
            let want = expect || place == Where::Local;
            report.ensure(ran == [want], rule);
        }
    }
}

fn value(kind: &str) -> ToolValue {
    ToolValue::new(KindName::parse(kind).expect("kind"), Text::new("x"))
}

/// Only `Note` is remote-safe; `Vault` is not and `Unlisted` is unknown.
struct OnlyNotes;

impl RemoteSafety for OnlyNotes {
    fn kind_is_remote_safe(&self, kind: &KindName) -> bool {
        kind.as_str() == "Note"
    }
}
