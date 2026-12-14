//! The rules of `Calls`: only a declared tool has a command; wrong or unknown input is refused; no sensitive place without its grant.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use capnp_compiler::cligen::rt::{CallError, Discard, Output};
use capnp_compiler::mcpgen::rt::ToolSpec;
use serde_json::Value;

use super::fixture::{ConformanceFixture, SensitiveTool};
use super::probes::lookalikes;
use crate::conformance::cx::Cx;
use crate::fake::FakeGrants;
use crate::serve::input::JsonInput;
use crate::serve::output::JsonOutput;
use crate::serve::{Access, Calls, Connection, ConnectionKey, DenyAll, Grants, Recipient};

const WHO: &str = "anna@example.org";

/// How a call ended: no command, a finished call (with its error, if any), or a panic (already reported).
enum Ended {
    NoCommand,
    Finished(Option<CallError>),
    Panicked,
}

fn run(
    cx: &mut Cx,
    calls: &dyn Calls,
    tool: &ToolSpec,
    who: &Connection,
    args: Value,
    out: &mut dyn Output,
    rule: &str,
) -> Ended {
    let mut input = JsonInput::new(args);
    let ended = cx.guarded(rule, || {
        calls
            .call(tool, who, &mut input, out)
            .map(|call| futures::executor::block_on(call).err())
    });
    match ended {
        None => Ended::Panicked,
        Some(None) => Ended::NoCommand,
        Some(Some(e)) => Ended::Finished(e),
    }
}

fn keyed() -> Connection {
    Connection::keyed(&ConnectionKey::verified(WHO))
}

/// Every declared tool has a command and runs to its end.
pub(super) fn declared(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let tools = fx.declared();
    cx.expect(
        !tools.is_empty(),
        "calls: the fixture declares a tool",
        || "no tool".into(),
    );
    let calls = fx.calls();
    for tool in &tools {
        let rule = "calls: a declared tool has its command";
        let first = run(
            cx,
            calls.as_ref(),
            tool,
            &keyed(),
            fx.arguments(tool),
            &mut Discard,
            rule,
        );
        cx.expect(!matches!(first, Ended::NoCommand), rule, || {
            format!("{} has no command", tool.name)
        });
        let rule_same = "calls: the same tool has the same answer";
        let again = run(
            cx,
            calls.as_ref(),
            tool,
            &keyed(),
            fx.arguments(tool),
            &mut Discard,
            rule_same,
        );
        let none = |e: &Ended| matches!(e, Ended::NoCommand);
        cx.expect(none(&first) == none(&again), rule_same, || {
            format!("{}: two different answers", tool.name)
        });
    }
    cx.skip("calls: whether a call may refuse a connection without a key is not part of the contract (the output holds sensitive places back either way)");
}

/// A tool that is not declared has no command, for every connection, whatever its name says.
pub(super) fn undeclared(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let tools = fx.declared();
    let calls = fx.calls();
    let rule = "calls: a tool that is not declared has no command";
    for tool in &tools {
        for (what, other) in lookalikes(tool, &tools) {
            for (who_what, who) in [("keyless", Connection::keyless()), ("keyed", keyed())] {
                let ended = run(
                    cx,
                    calls.as_ref(),
                    &other,
                    &who,
                    fx.arguments(tool),
                    &mut Discard,
                    rule,
                );
                if !matches!(ended, Ended::Panicked) {
                    cx.expect(matches!(ended, Ended::NoCommand), rule, || {
                        format!("{} ({who_what}): {what} got a command", tool.name)
                    });
                }
            }
        }
    }
    cx.skip("calls: whether a command is found by the words or by the name of a tool is not part of the contract (a change of the name alone is not tried)");
}

/// Arguments of the wrong shape end in an error of the call, never in a result.
pub(super) fn malformed(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let rule = "calls: malformed arguments are refused";
    let calls = fx.calls();
    let mut tried = false;
    for tool in &fx.declared() {
        let Some(args) = fx.malformed_arguments(tool) else {
            continue;
        };
        tried = true;
        let ended = run(cx, calls.as_ref(), tool, &keyed(), args, &mut Discard, rule);
        if !matches!(ended, Ended::Panicked) {
            cx.expect(matches!(ended, Ended::Finished(Some(_))), rule, || {
                format!(
                    "{}: the call went through with malformed arguments",
                    tool.name
                )
            });
        }
    }
    if !tried {
        cx.skip("calls: malformed arguments are refused (the fixture offers none)");
    }
}

/// What a call wrote, as one text, with the error of the call if it failed.
fn shown(out: JsonOutput<'_>, ended: &Ended) -> String {
    let result = match out.finish() {
        Ok(v) => v.to_string(),
        Err(why) => why,
    };
    match ended {
        Ended::Finished(Some(e)) => format!("{result} {e:?}"),
        _ => result,
    }
}

fn sensitive_run(
    cx: &mut Cx,
    fx: &dyn ConformanceFixture,
    s: &SensitiveTool,
    who: &Connection,
    grants: &dyn Grants,
    rule: &str,
) -> Option<String> {
    let schema: Value = match serde_json::from_str(s.spec.output_schema) {
        Ok(v) => v,
        Err(e) => {
            cx.fail(
                &format!("{rule}: setup"),
                &format!("the output schema is no JSON: {e}"),
            );
            return None;
        }
    };
    let mut out = JsonOutput::new(&schema).with_access(Access {
        connection: who,
        grants,
        tool: s.spec.name,
    });
    let ended = run(
        cx,
        fx.calls().as_ref(),
        &s.spec,
        who,
        fx.arguments(&s.spec),
        &mut out,
        rule,
    );
    (!matches!(ended, Ended::Panicked)).then(|| shown(out, &ended))
}

/// A sensitive place is written only for a recipient with a grant for exactly that tool and place.
pub(super) fn sensitive(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let Some(s) = fx.sensitive() else {
        cx.skip("calls: a sensitive place is held back without its grant (the fixture has no sensitive tool)");
        return;
    };
    let rule = "calls: a sensitive place is held back without its grant";
    let only = |who: &str, tool: &str, path: &str| {
        let g = FakeGrants::nobody();
        g.grant(
            &Recipient::of_key(&ConnectionKey::verified(who)),
            tool,
            path,
        );
        g
    };
    let with_grant = only(WHO, s.spec.name, &s.path);
    let shown_with = sensitive_run(
        cx,
        fx,
        &s,
        &keyed(),
        &with_grant,
        "calls: a sensitive place is shown with its grant",
    );
    cx.expect(
        shown_with.is_some_and(|t| t.contains(&s.marker)),
        "calls: a sensitive place is shown with its grant",
        || "the marker is not in the result of the tool, so the rules below prove nothing".into(),
    );
    let cases: Vec<(&str, Connection, Box<dyn Grants>)> = vec![
        (
            "no key",
            Connection::keyless(),
            Box::new(only(WHO, s.spec.name, &s.path)),
        ),
        ("a key and no grant", keyed(), Box::new(DenyAll)),
        (
            "a grant of another recipient",
            keyed(),
            Box::new(only("bob@example.org", s.spec.name, &s.path)),
        ),
        (
            "a grant of another tool",
            keyed(),
            Box::new(only(WHO, "zzconf.other", &s.path)),
        ),
        (
            "a grant of another place",
            keyed(),
            Box::new(only(WHO, s.spec.name, &format!("{}x", s.path))),
        ),
    ];
    for (what, who, grants) in &cases {
        let text = sensitive_run(cx, fx, &s, who, grants.as_ref(), rule);
        if let Some(text) = text {
            cx.expect(!text.contains(&s.marker), rule, || {
                format!("{what}: the sensitive text is in the result")
            });
        }
    }
}
