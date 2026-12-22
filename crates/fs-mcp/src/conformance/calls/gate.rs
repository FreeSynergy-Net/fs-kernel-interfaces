//! The rules of the door: no call without a verified key, and tools only on a bot or AI seat.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).
//!
//! A connection without a key never reaches `Calls::call`: the refusal comes first, so a write never happens before the
//! output holds something back. The tools are composed with a seat that is not a person in person; a person's own seat is
//! refused at startup, where the connection is known.

use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_interfaces::object::ProfileRef;
use fs_kernel_types::BasicValue;

use super::door::Counting;
use super::fixture::ConformanceFixture;
use super::rules::keyed;
use crate::conformance::cx::Cx;
use crate::serve::Connection;

/// Is this the answer of a refused call: a tool error, or a protocol error?
fn is_refusal(answer: &Result<serde_json::Value, crate::serve::rpc::RpcError>) -> bool {
    match answer {
        Ok(v) => v.get("isError").and_then(serde_json::Value::as_bool) == Some(true),
        Err(_) => true,
    }
}

/// A connection without a key never reaches the command; a connection with a key does (so the rule is not vacuous).
pub(super) fn no_key_no_call(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let rule = "calls: a connection without a key never reaches the command";
    let rule_keyed = "calls: a connection with a key reaches the command";
    let program = fx.calls();
    let door = fx.door();
    let mut reached = 0;
    for tool in &fx.declared() {
        let counted = Counting::new(program.as_ref());
        let answer = cx.guarded(rule, || {
            door.tools_call(&counted, tool, &Connection::keyless(), fx.arguments(tool))
        });
        if let Some(answer) = answer {
            cx.expect(counted.hits() == 0, rule, || {
                format!("{}: the command was reached without a key", tool.name)
            });
            cx.expect(is_refusal(&answer), rule, || {
                format!("{}: a call without a key was not refused", tool.name)
            });
        }
        let counted = Counting::new(program.as_ref());
        if cx
            .guarded(rule_keyed, || {
                door.tools_call(&counted, tool, &keyed(), fx.arguments(tool))
            })
            .is_some()
            && counted.hits() == 1
        {
            reached += 1;
        }
    }
    cx.expect(reached > 0, rule_keyed, || {
        "no declared tool was reached with a key and its arguments, so the rule above proves nothing".into()
    });
}

/// The context of a connection of `actor`, for a made-up system user.
fn connection_of(actor: Actor) -> Option<Context> {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let person = fs_kernel_types::PersonRef {
        id: fs_kernel_types::Reference::parse("https://example.net/people/ada").ok()?,
        art: fs_kernel_types::PersonArt::Person,
        abzug: None,
    };
    Some(Context::from_connection(caller, actor, person))
}

/// The program is composed on a bot or AI seat and never on a person's own: the person's seat is refused at startup.
pub(super) fn seat(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let rule = "calls: a person's own seat is refused at startup";
    let (Some(person), Some(bot)) = (connection_of(Actor::Person), connection_of(Actor::Bot))
    else {
        cx.fail(rule, "the probe connections could not be made");
        return;
    };
    match fx.compose(&person) {
        None => cx.skip("calls: a person's own seat is refused at startup (the fixture cannot compose the program)"),
        Some(on_person) => {
            cx.expect(on_person.is_err(), rule, || {
                "the tools were composed on the seat of a person in person".into()
            });
            let on_run = connection_of(Actor::Person).and_then(|c| Some(c.in_run(ProfileRef::named("probe").ok()?)));
            cx.expect(
                on_run.is_some_and(|seat| matches!(fx.compose(&seat), Some(Ok(_)))),
                "calls: a run on a person's seat is accepted at startup",
                || "a run on a person's seat was refused: only a person in person is".into(),
            );
            let on_bot = fx.compose(&bot);
            cx.expect(
                matches!(on_bot, Some(Ok(_))),
                "calls: a bot or AI seat is accepted at startup",
                || "a bot seat was refused".into(),
            );
        }
    }
}
