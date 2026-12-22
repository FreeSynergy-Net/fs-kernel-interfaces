//! `Stamped::with_args`: only the arguments change; the sender and the time stay. Needs feature `fake`.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::{Actor, Caller, Context, Value};
use fs_kernel_interfaces::object::{Command, CommandKey, KindName, Proof};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::{CheckedName, Utc};

fn seat() -> Context {
    Context::from_connection(
        Caller::Connection {
            system_id: "1000".into(),
            system_name: None,
        },
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

#[test]
fn with_args_replaces_only_the_arguments() {
    let at = Utc::from_millis(42);
    let first = Command::new(
        KindName::parse("Person").expect("a kind name"),
        "Update",
        &CommandKey::parse("person.update").expect("a command key"),
    )
    .on("p1")
    .arg("name", "old")
    .proving("name", Proof::new("aaa").expect("a proof"))
    .stamped_by_connection(seat(), at);

    let second = first.with_args(vec![Value::new("name", "new"), Value::new("city", "Bonn")]);

    assert_eq!(format!("{:?}", second.who()), format!("{:?}", first.who()));
    assert_eq!(second.at(), at);
    assert_eq!(second.command().what.args.len(), 2);
    assert_eq!(second.command().what.args[0].text, "new");
    assert!(second.command().proof_for("name").is_err());
    assert!(second.command().proofs.is_empty());
    assert_eq!(second.command().kind, first.command().kind);
    assert_eq!(second.command().activity, first.command().activity);
    assert_eq!(second.command().what.command, first.command().what.command);
    assert_eq!(second.command().what.record, first.command().what.record);

    assert_eq!(first.command().what.args.len(), 1);
    assert_eq!(first.command().what.args[0].text, "old");
    assert_eq!(first.command().proofs.len(), 1);
    assert!(first.command().proof_for("name").is_ok());
    assert_eq!(first.at(), at);
}
