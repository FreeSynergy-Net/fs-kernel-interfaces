//! The object model base contract (`fs_interfaces::object`): the router, a link and the parent trait.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::cell::RefCell;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use fs_interfaces::module::{Applied, Page, PageQuery};
use fs_interfaces::object::{
    Command, Disclosure, Dispatch, Keyed, Link, Node, Object, ObjectRef, Registry, Reply, Router,
    TreeAsk,
};

/// The futures of this contract never wait in these tests: one poll must finish them.
fn now<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("a test future waited"),
    }
}

// ---- router, link, parent ----

type Seen = Rc<RefCell<Vec<String>>>;

/// A link that serves one kind and writes down what reached it.
struct Fake {
    key: &'static str,
    kind: &'static str,
    seen: Seen,
}

impl Keyed for Fake {
    fn key(&self) -> &str {
        self.key
    }
}

impl Dispatch for Fake {
    fn send(&self, command: Command) -> Reply<'_, Applied> {
        let record = command.what.record.clone().unwrap_or_default();
        self.seen.borrow_mut().push(format!(
            "{} send {} {} {} {record}",
            self.key, command.kind, command.activity, command.what.command
        ));
        Box::pin(async move { Ok(Applied::default()) })
    }

    fn page<'a>(&'a self, kind: &'a str, _query: PageQuery) -> Reply<'a, Page> {
        self.seen
            .borrow_mut()
            .push(format!("{} page {kind}", self.key));
        Box::pin(async move { Ok(Page::default()) })
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        self.seen.borrow_mut().push(format!(
            "{} tree {} {} {}",
            self.key, ask.kind, ask.root, ask.depth
        ));
        Box::pin(async move { Ok(Node::new(&ask.kind, &ask.root)) })
    }
}

impl Link for Fake {
    fn serves(&self, kind: &str) -> bool {
        kind == self.kind
    }
}

fn router(links: &[(&'static str, &'static str)]) -> (Router, Seen) {
    let seen = Seen::default();
    let mut registry: Registry<dyn Link> = Registry::new();
    for (key, kind) in links {
        registry
            .register(Box::new(Fake {
                key,
                kind,
                seen: seen.clone(),
            }))
            .unwrap();
    }
    (Router::new(registry), seen)
}

#[test]
fn router_finds_the_link_of_the_kind() {
    let (bus, seen) = router(&[("people", "Person"), ("groups", "Group")]);
    now(bus.send(Command::new("Group", "Update", "group.rename").on("g1"))).unwrap();
    now(bus.page("Person", PageQuery::default())).unwrap();
    now(bus.tree({
        let mut ask = TreeAsk::new("single-record@1.2.0", 2, Disclosure::everything());
        ask.kind = "Person".into();
        ask.root = "p1".into();
        ask
    }))
    .unwrap();
    assert_eq!(
        *seen.borrow(),
        [
            "groups send Group Update group.rename g1",
            "people page Person",
            "people tree Person p1 2",
        ]
    );
}

#[test]
fn router_refuses_an_unknown_kind_on_every_way() {
    let (bus, seen) = router(&[("people", "Person")]);
    let sent = now(bus.send(Command::new("Task", "Create", "task.create"))).unwrap_err();
    assert_eq!((sent.kind.as_str(), sent.status), ("unknown-kind", 404));
    assert_eq!(
        now(bus.page("Task", PageQuery::default()))
            .unwrap_err()
            .status,
        404
    );
    let mut ask = TreeAsk::default();
    ask.kind = "Task".into();
    assert_eq!(now(bus.tree(ask)).unwrap_err().status, 404);
    assert!(seen.borrow().is_empty());
}

#[test]
fn router_refuses_a_kind_two_links_claim_and_reaches_neither() {
    let (mut bus, seen) = router(&[("people", "Person")]);
    // A link loaded later, with a key that sorts first, claims the same kind.
    bus.links_mut()
        .register(Box::new(Fake {
            key: "a-later",
            kind: "Person",
            seen: seen.clone(),
        }))
        .unwrap();
    let no = now(bus.send(Command::new("Person", "Update", "person.update"))).unwrap_err();
    assert_eq!((no.kind.as_str(), no.status), ("ambiguous-kind", 409));
    assert_eq!(
        now(bus.page("Person", PageQuery::default()))
            .unwrap_err()
            .status,
        409
    );
    assert!(seen.borrow().is_empty());
}

#[test]
fn object_sets_kind_and_record_whatever_the_caller_wrote() {
    let (bus, seen) = router(&[("people", "Person"), ("groups", "Group")]);
    let person = ObjectRef::new("Person", "p1");

    now(person.execute(
        &bus,
        person.command("Update", "person.update").arg("name", "Ada"),
    ))
    .unwrap();
    // A command written for another kind and record still goes to THIS object.
    let foreign = Command::new("Group", "Delete", "person.delete").on("g9");
    now(person.execute(&bus, foreign)).unwrap();
    let mut ask = TreeAsk::new("single-record@1.2.0", 1, Disclosure::default());
    ask.kind = "Group".into();
    ask.root = "g9".into();
    let tree = now(person.to_tree(&bus, ask)).unwrap();

    assert_eq!((tree.kind.as_str(), tree.id.as_str()), ("Person", "p1"));
    assert_eq!(
        *seen.borrow(),
        [
            "people send Person Update person.update p1",
            "people send Person Delete person.delete p1",
            "people tree Person p1 1",
        ]
    );
}
