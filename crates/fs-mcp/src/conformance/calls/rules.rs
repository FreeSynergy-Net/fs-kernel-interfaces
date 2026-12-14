//! The rules of `Calls`: only a declared tool has a command; wrong or unknown input is refused; no sensitive place without its grant.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use capnp_compiler::cligen::rt::{CallError, Discard, Output};
use capnp_compiler::mcpgen::rt::ToolSpec;
use serde_json::Value;

use super::fixture::ConformanceFixture;
use super::probes::{lookalikes, renamed};
use crate::conformance::cx::Cx;
use crate::serve::input::JsonInput;
use crate::serve::{Calls, Connection, ConnectionKey, Refused};

pub(super) const WHO: &str = "anna@example.org";

/// How a call ended: no command, a finished call (with its error, if any), or a panic (already reported).
pub(super) enum Ended {
    NoCommand(Refused),
    Finished(Option<CallError>),
    Panicked,
}

pub(super) fn run(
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
        Some(Err(refused)) => Ended::NoCommand(refused),
        Some(Ok(e)) => Ended::Finished(e),
    }
}

pub(super) fn keyed() -> Connection {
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
        cx.expect(!matches!(first, Ended::NoCommand(_)), rule, || {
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
        let none = |e: &Ended| matches!(e, Ended::NoCommand(_));
        cx.expect(none(&first) == none(&again), rule_same, || {
            format!("{}: two different answers", tool.name)
        });
    }
    cx.skip("calls: whether a call may refuse a connection without a key is not part of the contract (the output holds sensitive places back either way)");
}

/// Is this the typed refusal of a tool that has no command? `Undeclared` or `Malformed` for every connection; `NoKey` too for
/// one without a key (a program may refuse it first).
fn refused_as_undeclared(ended: &Ended, keyless: bool) -> bool {
    match ended {
        Ended::NoCommand(Refused::Undeclared | Refused::Malformed) => true,
        Ended::NoCommand(Refused::NoKey) => keyless,
        _ => false,
    }
}

/// A tool that is not declared has no command, for every connection, whatever its name says.
pub(super) fn undeclared(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let tools = fx.declared();
    let calls = fx.calls();
    let rule = "calls: a tool that is not declared has no command";
    for tool in &tools {
        for (what, other) in lookalikes(tool, &tools) {
            for (who_what, who, keyless) in [
                ("keyless", Connection::keyless(), true),
                ("keyed", keyed(), false),
            ] {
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
                    cx.expect(refused_as_undeclared(&ended, keyless), rule, || {
                        format!("{} ({who_what}): {what} got a command", tool.name)
                    });
                }
            }
        }
    }
    let rule = "calls: another name with the same words has no command";
    for tool in &tools {
        for (who_what, who, keyless) in [
            ("keyless", Connection::keyless(), true),
            ("keyed", keyed(), false),
        ] {
            let ended = run(
                cx,
                calls.as_ref(),
                &renamed(tool),
                &who,
                fx.arguments(tool),
                &mut Discard,
                rule,
            );
            if !matches!(ended, Ended::Panicked) {
                cx.expect(refused_as_undeclared(&ended, keyless), rule, || {
                    format!(
                        "{} ({who_what}): the same words under another name got a command",
                        tool.name
                    )
                });
            }
        }
    }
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
