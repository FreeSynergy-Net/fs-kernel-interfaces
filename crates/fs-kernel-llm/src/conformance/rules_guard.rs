//! Rules 6, 7, 9, 13, 14: no secret in any type, unknown usage stays unknown, nothing not-for-remote leaves, thinking stays with
//! its provider and model, tool names map one to one.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the transport under test).

use std::fmt::Write;
use std::sync::Arc;

use fs_kernel_types::{CheckedName, KindName};

use super::fixture::{Part, Report, TransportFixture};
use super::kit_data::{actor, ask, budget, key, model, provider};
use super::support::{drain, events, local, plain_ask, playing, text};
use crate::{
    EventBody, ModelName, ProviderText, RemoteSafety, ReplayToken, Role, StopReason, Text,
    Thinking, ThinkingKind, ToolResult, ToolValue, TransportKind, TurnMessage, Usage, Where,
};

pub(super) async fn run(report: &mut Report, fixture: &dyn TransportFixture) {
    no_secret(report, fixture).await;
    unknown_usage(report, fixture).await;
    not_for_remote(report, fixture).await;
    thinking_stays_home(report, fixture).await;
    tool_names(report, fixture);
}

async fn no_secret(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 6: no Debug or Display shows the key; a refused provider is a TransportRefusal, never a panic";
    let canary = "sk-canary-7f3a9c1d";
    let transport = fixture.refusing(canary);
    let mut stream = transport.turn(&plain_ask());
    let first = stream.next().await;
    let Some(Err(refusal)) = first else {
        report.fail(
            rule,
            Some("a refused provider did not end in a TransportRefusal"),
        );
        return;
    };
    report.ensure(refusal.kind() == TransportKind::KeyRefused, rule);
    let mut shown = format!("{refusal:?}{refusal}");
    shown.push_str(refusal.message().map_or("", ProviderText::as_str));
    shown.push_str(refusal.request().map_or("", |r| r.as_str()));
    let (fake, _) = local(fixture, vec![text(canary), Part::Stop(StopReason::End)]);
    let carrying = ask(model("model-a"), budget())
        .with_message(TurnMessage::new(Role::User, Text::new(canary)))
        .with_tool_results(vec![ToolResult::done(
            crate::CallId::new("c1").expect("id"),
            ToolValue::new(KindName::parse("Note").expect("kind"), Text::new(canary)),
        )]);
    let token = ReplayToken::new(
        provider("p", Where::Remote),
        ModelName::new("m").expect("m"),
        canary,
    );
    let thinking = Thinking::new(ThinkingKind::Summary, Text::new(canary)).with_replay(token);
    let _ = write!(
        shown,
        "{carrying:?}{thinking:?}{:?}{:?}",
        ProviderText::new(canary),
        Text::new(canary)
    );
    let mut stream = fake.turn(&carrying);
    for item in drain(stream.as_mut()).await {
        let _ = write!(shown, "{item:?}");
    }
    report.ensure(!shown.contains(canary), rule);
}

async fn unknown_usage(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 7: unknown usage stays Unknown (never estimated)";
    let (transport, _) = local(fixture, vec![text("a"), Part::Stop(StopReason::End)]);
    let mut stream = transport.turn(&plain_ask());
    let items = drain(stream.as_mut()).await;
    let none = events(&items)
        .iter()
        .all(|e| !matches!(e.body(), EventBody::Usage(_) | EventBody::UsageFinal(_)));
    report.ensure(none, rule);
    report.ensure(transport.usage(plain_ask().turn()) == Usage::Unknown, rule);
}

struct OnlyNotes;

impl RemoteSafety for OnlyNotes {
    fn kind_is_remote_safe(&self, kind: &KindName) -> bool {
        kind.as_str() == "Note"
    }
}

fn done(id: &str, kind: &str) -> ToolResult {
    let value = ToolValue::new(KindName::parse(kind).expect("kind"), Text::new("x"));
    ToolResult::done(crate::CallId::new(id).expect("id"), value)
}

async fn not_for_remote(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 9: a remote provider never receives a result of a not-for-remote kind";
    let results = vec![done("r1", "Note"), done("r2", "Vault")];
    for (place, rule_set, expect) in [
        (Where::Remote, true, [true, false]),
        (Where::Remote, false, [false, false]),
        (Where::Local, false, [true, true]),
    ] {
        let (transport, _) = playing(
            fixture,
            "some-provider",
            place,
            vec![text("ok"), Part::Stop(StopReason::End)],
        );
        let mut ask = plain_ask().with_tool_results(results.clone());
        if rule_set {
            ask = ask.with_remote_rule(Arc::new(OnlyNotes));
        }
        let mut stream = transport.turn(&ask);
        let _ = stream.next().await;
        let sent = transport.observed().results_sent;
        let ran: Vec<bool> = sent.iter().map(|r| r.outcome().ran()).collect();
        report.ensure(ran == expect, rule);
    }
}

async fn thinking_stays_home(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule =
        "row 13: thinking goes back only to the same provider and model; on a switch it is dropped";
    let home = provider("provider-a", Where::Remote);
    let token = ReplayToken::new(home, ModelName::new("model-a").expect("m"), "signature");
    let block = Thinking::new(ThinkingKind::Summary, Text::new("t")).with_replay(token);
    let history = TurnMessage::new(Role::Assistant, Text::new("a")).with_thinking(vec![block]);
    for (name, model_name, kept) in [
        ("provider-a", "model-a", 1),
        ("provider-b", "model-a", 0),
        ("provider-a", "model-b", 0),
    ] {
        let (transport, _) = playing(
            fixture,
            name,
            Where::Remote,
            vec![text("ok"), Part::Stop(StopReason::End)],
        );
        let ask = ask(model(model_name), budget()).with_message(history.clone());
        let mut stream = transport.turn(&ask);
        let _ = stream.next().await;
        let got = transport
            .observed()
            .messages_sent
            .first()
            .map(|m| m.thinking().len());
        report.ensure(got == Some(kept), rule);
    }
}

fn tool_names(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 14: tool names map one to one; a collision is refused when built; an unknown name resolves to nothing";
    let (transport, _) = local(fixture, Vec::new());
    report.ensure(
        transport
            .tool_names(&[key("notes.add_it"), key("notes_add.it")])
            .is_err(),
        rule,
    );
    let offered = [key("files.read"), key("notes.add")];
    match transport.tool_names(&offered) {
        Ok(names) => {
            let back = names
                .wire(&offered[0])
                .and_then(|w| names.resolve(w.as_str()));
            report.ensure(
                back == Some(&offered[0]) && names.resolve("never-offered").is_none(),
                rule,
            );
        }
        Err(_) => report.fail(rule, Some("a distinct pair was refused")),
    }
    let _ = actor();
}
