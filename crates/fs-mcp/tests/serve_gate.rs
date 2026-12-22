//! The server refuses `tools/call` without a verified key before the program is asked, and the tools run only on a bot or AI
//! seat. Pattern: none (tests).

mod support;

use fs_kernel_interfaces::module::{Actor, Caller, Context};
use fs_kernel_mcp::serve::{BotSeat, DenyAll, PersonSeat, Refused, Server, Started, TasksCalls};
use fs_kernel_mcp::tasks_mcp;
use fs_kernel_types::BasicValue;
use serde_json::json;
use support::serve::{ask, bot_seat, catalog, client, info, keyed, meta, request};

fn call_line() -> String {
    request(
        1,
        "tools/call",
        json!({"_meta": meta(None), "name": "tasks.capabilities", "arguments": {}}),
    )
}

#[test]
fn a_call_without_a_key_is_refused_and_the_program_is_not_asked() {
    let (tasks, log) = client();
    // the default server has no key
    let server = Server::new(
        TasksCalls::new(tasks, bot_seat()),
        tasks_mcp::TOOLS,
        &catalog(),
        &Started,
        info(),
    )
    .unwrap();
    let r = ask(&server, &call_line());
    assert_eq!(r["result"]["isError"], true, "{r}");
    assert_eq!(
        r["result"]["content"][0]["text"],
        Refused::NoKey.to_string(),
        "{r}"
    );
    assert!(log.borrow().is_empty(), "the program was asked: {log:?}");
    // an unknown tool and a tool that does not fit give the same answer: nothing is learned about the tools without a key
    for name in ["tasks.nonexistent", "tasks.capabilities"] {
        let line = request(
            2,
            "tools/call",
            json!({"_meta": meta(None), "name": name, "arguments": {"junk": 1}}),
        );
        assert_eq!(ask(&server, &line)["result"]["isError"], true);
    }
    assert!(log.borrow().is_empty());
}

#[test]
fn with_a_key_the_same_call_reaches_the_program() {
    let (tasks, _log) = client();
    let server = Server::new(
        TasksCalls::new(tasks, bot_seat()),
        tasks_mcp::TOOLS,
        &catalog(),
        &Started,
        info(),
    )
    .unwrap()
    .with_access(keyed(), Box::new(DenyAll));
    let r = ask(&server, &call_line());
    // the fake program does not implement this one: what matters is that the call got to the program, not past the gate
    assert_ne!(
        r["result"]["content"][0]["text"],
        Refused::NoKey.to_string(),
        "{r}"
    );
    assert!(
        r["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("the program answered"),
        "{r}"
    );
}

fn seat_of(actor: Actor) -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let person = fs_kernel_types::PersonRef {
        id: fs_kernel_types::Reference::parse("https://example.net/people/ada").unwrap(),
        art: fs_kernel_types::PersonArt::Person,
        abzug: None,
    };
    Context::from_connection(caller, actor, person)
}

#[test]
fn a_person_in_person_has_no_bot_seat() {
    assert_eq!(
        BotSeat::of(&seat_of(Actor::Person)).unwrap_err(),
        PersonSeat
    );
    assert!(BotSeat::of(&seat_of(Actor::Bot)).is_ok());
}

#[test]
fn a_run_on_a_persons_seat_is_accepted() {
    let run = fs_kernel_interfaces::object::ProfileRef::named("sealed").unwrap();
    let seat = seat_of(Actor::Person).in_run(run);
    assert!(!seat.in_person());
    assert!(BotSeat::of(&seat).is_ok());
}
