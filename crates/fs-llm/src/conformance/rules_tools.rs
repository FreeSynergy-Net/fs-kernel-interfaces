//! Rules 2a, 4, 4a, 8, 10: tool calls are requests; the gate order; results go back; arguments are refused first.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the transport and the gate under test).

use fs_kernel_interfaces::module::Value;

use super::fixture::{GateSetup, GateUnderTest, Part, Report, TransportFixture};
use super::kit_data::{actor, gate_setup, key, run as run_mark};
use super::support::{drain, local, plain_ask, text};
use crate::{
    AuditEntry, CallId, CallScope, RefusalNote, StopReason, ToolCall, ToolOutcome, ToolRefusal,
    ToolResult, TurnCollector,
};

pub(super) async fn run(report: &mut Report, fixture: &dyn TransportFixture) {
    refusal_after_tool_block(report, fixture).await;
    unreadable_calls(report, fixture).await;
    let setup = gate_setup();
    order_of_the_gate(report, fixture, &setup).await;
    rights_allow_and_audit(report, fixture, &setup).await;
    results_keep_ids(report, fixture, &setup).await;
    arguments_first(report, fixture, &setup).await;
}

fn call(id: &str, command: &str, args: &[(&str, &str)]) -> ToolCall {
    let values = args.iter().map(|(p, t)| Value::new(p, t)).collect();
    ToolCall::new(CallId::new(id).expect("call id"), key(command), values)
}

fn script_call(id: &str, command: &str, path: &str) -> Part {
    Part::ToolCall(
        id.to_owned(),
        key(command),
        vec![("path".to_owned(), path.to_owned())],
    )
}

async fn round(fixture: &dyn TransportFixture, parts: Vec<Part>) -> crate::Round {
    let (transport, _) = local(fixture, parts);
    let mut stream = transport.turn(&plain_ask());
    let mut collector = TurnCollector::new();
    for item in drain(stream.as_mut()).await.iter().flatten() {
        collector.push(item);
    }
    collector.finish()
}

async fn refusal_after_tool_block(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 2a: a complete tool block followed by a refusal runs and decides nothing";
    let refused = round(
        fixture,
        vec![
            script_call("c1", "files.read", "x"),
            Part::Stop(StopReason::Refusal(RefusalNote::default())),
        ],
    )
    .await;
    report.ensure(
        refused.calls().is_empty() && refused.rejected().is_empty(),
        rule,
    );
    let used = round(
        fixture,
        vec![
            script_call("c1", "files.read", "x"),
            Part::Stop(StopReason::ToolUse),
        ],
    )
    .await;
    report.ensure(used.calls().len() == 1, rule);
}

async fn unreadable_calls(report: &mut Report, fixture: &dyn TransportFixture) {
    let rule = "row 8c: a call with invalid arguments or an unknown name is refused under its own call id, never forwarded";
    let parts = vec![
        Part::InvalidToolArgs("c1".to_owned()),
        Part::UnknownTool("c2".to_owned()),
        script_call("c3", "files.read", "x"),
        Part::Stop(StopReason::ToolUse),
    ];
    let got = round(fixture, parts).await;
    let reason_of = |id: &str| {
        got.rejected()
            .iter()
            .find(|r| r.call().as_str() == id)
            .map(|r| r.outcome().clone())
    };
    report.ensure(
        reason_of("c1") == Some(ToolOutcome::Refused(ToolRefusal::BadValue)),
        rule,
    );
    report.ensure(
        reason_of("c2") == Some(ToolOutcome::Refused(ToolRefusal::UnknownCommand)),
        rule,
    );
    report.ensure(
        got.calls().len() == 1 && got.calls()[0].call().as_str() == "c3",
        rule,
    );
}

fn scope() -> CallScope {
    CallScope::of(&plain_ask())
}

async fn order_of_the_gate(report: &mut Report, fixture: &dyn TransportFixture, setup: &GateSetup) {
    let rule = "row 4: a tool call is a request; outside the profile = refused, human only = proposal, nothing runs";
    let gate: Box<dyn GateUnderTest> = fixture.gate(setup);
    let outside = gate.decide(&scope(), &call("a", "build.run", &[])).await;
    let human = gate
        .decide(&scope(), &call("b", "files.write", &[("path", "x")]))
        .await;
    let barred = gate.decide(&scope(), &call("c", "shell.run", &[])).await;
    report.ensure(
        outside.outcome() == &ToolOutcome::Refused(ToolRefusal::NotInProfile),
        rule,
    );
    report.ensure(matches!(human.outcome(), ToolOutcome::Proposed(_)), rule);
    report.ensure(
        barred.outcome() == &ToolOutcome::Refused(ToolRefusal::NotForAi),
        rule,
    );
    report.ensure(gate.executed().is_empty(), rule);
}

async fn rights_allow_and_audit(
    report: &mut Report,
    fixture: &dyn TransportFixture,
    setup: &GateSetup,
) {
    let rule = "row 4a: the rights are the AI actor's, the person's Allow only narrows, every Allow and refusal is an audit line with actor and run";
    let gate = fixture.gate(setup);
    let no_right = gate.decide(&scope(), &call("a", "mail.send", &[])).await;
    let no_allow = gate.decide(&scope(), &call("b", "calendar.add", &[])).await;
    let done = gate
        .decide(&scope(), &call("c", "notes.add", &[("title", "t")]))
        .await;
    let again = gate.decide(&scope(), &call("d", "build.run", &[])).await;
    report.ensure(
        no_right.outcome() == &ToolOutcome::Refused(ToolRefusal::ActorNotAllowed),
        rule,
    );
    report.ensure(
        no_allow.outcome() == &ToolOutcome::Refused(ToolRefusal::PersonDenied),
        rule,
    );
    report.ensure(done.outcome().ran(), rule);
    report.ensure(
        again.outcome() == &ToolOutcome::Refused(ToolRefusal::NotInProfile),
        rule,
    );
    report.ensure(gate.executed() == [key("notes.add")], rule);
    let lines = gate.audit_lines();
    report.ensure(lines.len() == 4, rule);
    report.ensure(
        lines
            .iter()
            .all(|l| l.actor() == &actor() && l.run() == &run_mark()),
        rule,
    );
    report.ensure(
        lines
            .iter()
            .any(|l| l.entry() == AuditEntry::Allowed && l.command() == &key("notes.add")),
        rule,
    );
}

async fn results_keep_ids(report: &mut Report, fixture: &dyn TransportFixture, setup: &GateSetup) {
    let rule = "row 8: refused and proposed calls come back as results under their call ids; parallel calls keep their ids";
    let gate = fixture.gate(setup);
    let calls = vec![
        call("p1", "files.read", &[("path", "a")]),
        call("p2", "build.run", &[]),
        call("p3", "files.write", &[("path", "b")]),
    ];
    let results: Vec<ToolResult> = gate.decide_all(&scope(), &calls).await;
    let same_ids = results.len() == 3
        && results
            .iter()
            .zip(&calls)
            .all(|(r, c)| r.call() == c.call());
    report.ensure(same_ids, rule);
    let shapes = results
        .iter()
        .map(|r| matches!(r.outcome(), ToolOutcome::Done(_)))
        .collect::<Vec<_>>();
    report.ensure(shapes == [true, false, false], rule);
    report.ensure(
        results.iter().skip(1).all(|r| r.model_text().is_some()),
        rule,
    );
    let (transport, _) = local(fixture, vec![text("ok"), Part::Stop(StopReason::End)]);
    let ask = plain_ask().with_tool_results(results.clone());
    let mut stream = transport.turn(&ask);
    let _ = stream.next().await;
    report.ensure(transport.observed().results_sent == results, rule);
}

async fn arguments_first(report: &mut Report, fixture: &dyn TransportFixture, setup: &GateSetup) {
    let rule = "row 10: extra or unknown arguments are refused before any rule is asked";
    let cases = [
        (
            call("e1", "files.read", &[("path", "x"), ("evil", "y")]),
            ToolRefusal::UnknownParam,
        ),
        (call("e2", "files.read", &[]), ToolRefusal::MissingParam),
        (
            call("e3", "notes.add", &[("title", "t"), ("count", "abc")]),
            ToolRefusal::BadValue,
        ),
        (
            call("e4", "files.read", &[("path", "x"), ("path", "y")]),
            ToolRefusal::TooManyValues,
        ),
        (call("e5", "nothing.here", &[]), ToolRefusal::UnknownCommand),
    ];
    for (bad, reason) in cases {
        let gate = fixture.gate(setup);
        let result = gate.decide(&scope(), &bad).await;
        report.ensure(result.outcome() == &ToolOutcome::Refused(reason), rule);
        report.ensure(
            gate.rules_asked().is_empty() && gate.executed().is_empty(),
            rule,
        );
    }
}
