//! The mark of the connection in a `Context` (`module::ConnectionMark`): same connection, living connection, nothing else. Needs feature `fake`.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::{Actor, Caller, Connection, ConnectionMark, Context};
use fs_kernel_interfaces::object::Command;
use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{CheckedName, KindName};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::Utc;

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

fn seat() -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(
        caller,
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

#[test]
fn a_context_without_a_connection_is_the_same_as_nothing() {
    let (one, two) = (seat(), seat());
    assert!(!one.link().living());
    assert!(!one.link().same(two.link()));
    assert!(!one.link().same(one.link()), "not even as itself");
    assert!(!ConnectionMark::default().same(&ConnectionMark::default()));
}

#[test]
fn every_command_of_one_connection_carries_the_same_mark() {
    let line = Connection::new();
    let cx = seat().over(&line);
    let first = Command::new(kn("Package"), "Install", &ck("package.install"))
        .stamped_by_connection(cx.clone(), Utc::from_millis(0));
    let second = Command::new(kn("Package"), "Commit", &ck("package.commit"))
        .stamped_by_connection(cx, Utc::from_millis(1));
    assert!(first.who().link().same(second.who().link()));
    assert!(first.who().link().living());
}

#[test]
fn two_connections_of_the_same_person_are_not_the_same() {
    let (a, b) = (Connection::new(), Connection::new());
    let (one, two) = (seat().over(&a), seat().over(&b));
    assert!(!one.link().same(two.link()));
}

#[test]
fn the_mark_stops_living_with_its_connection_and_never_becomes_another() {
    let line = Connection::new();
    let kept = seat().over(&line).link().clone();
    drop(line);
    assert!(!kept.living());
    // many new connections: none of them is taken for the ended one
    for _ in 0..64 {
        let next = Connection::new();
        assert!(!kept.same(&next.link()));
    }
    assert!(kept.same(&kept.clone()), "it still names the one it was");
}

#[test]
fn a_tied_context_keeps_its_connection() {
    let (a, b) = (Connection::new(), Connection::new());
    let cx = seat().over(&a).over(&b);
    assert!(cx.link().same(&a.link()));
    assert!(!cx.link().same(&b.link()));
}
