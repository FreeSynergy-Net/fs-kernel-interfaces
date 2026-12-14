//! The object model base contract (`fs_kernel_interfaces::object`): the router, a link and the parent trait.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{CheckedName, KindName};
use std::cell::RefCell;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use fs_kernel_interfaces::module::{Applied, Page, PageQuery};
use fs_kernel_interfaces::object::{
    Command, Disclosure, Dispatch, Keyed, Link, Node, Object, ObjectRef, Reply, Router, TreeAsk,
};

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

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

    fn page<'a>(&'a self, kind: &'a KindName, _query: PageQuery) -> Reply<'a, Page> {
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
        Box::pin(async move { Ok(Node::new(ask.kind.as_str(), &ask.root)) })
    }
}

impl Link for Fake {
    fn kinds(&self) -> Vec<KindName> {
        vec![kn(self.kind)]
    }
}

fn router(links: &[(&'static str, &'static str)]) -> (Router, Seen) {
    let seen = Seen::default();
    let mut router = Router::new();
    for (key, kind) in links {
        router
            .add(Box::new(Fake {
                key,
                kind,
                seen: seen.clone(),
            }))
            .unwrap();
    }
    (router, seen)
}

#[test]
fn router_finds_the_link_of_the_kind() {
    let (bus, seen) = router(&[("people", "Person"), ("groups", "Group")]);
    now(bus.send(Command::new(kn("Group"), "Update", &ck("group.rename")).on("g1"))).unwrap();
    now(bus.page(&kn("Person"), PageQuery::default())).unwrap();
    let root = ObjectRef::new(kn("Person"), "p1");
    let ask = TreeAsk::new(&root, "single-record@1.2.0", 2, Disclosure::everything());
    now(bus.tree(ask)).unwrap();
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
    let sent = now(bus.send(Command::new(kn("Task"), "Create", &ck("task.create")))).unwrap_err();
    assert_eq!(
        (sent.kind().key(), sent.status().code()),
        ("unknown-kind", 404)
    );
    assert_eq!(
        now(bus.page(&kn("Task"), PageQuery::default()))
            .unwrap_err()
            .status()
            .code(),
        404
    );
    let root = ObjectRef::new(kn("Task"), "t1");
    let ask = TreeAsk::new(&root, "single-record@1.2.0", 0, Disclosure::default());
    assert_eq!(now(bus.tree(ask)).unwrap_err().status().code(), 404);
    assert!(seen.borrow().is_empty());
}

#[test]
fn a_later_link_can_neither_take_a_kind_over_nor_take_it_down() {
    let (mut bus, seen) = router(&[("people", "Person")]);
    // A link loaded later, with a key that sorts first, claims the same kind: it is refused as a whole.
    let later = |key| {
        Box::new(Fake {
            key,
            kind: "Person",
            seen: seen.clone(),
        })
    };
    let no = bus
        .add(later("a-later"))
        .expect_err("the second claim is refused");
    assert_eq!(
        (no.kind().key(), no.status().code(), no.detail()),
        ("ambiguous-kind", 409, "Person")
    );
    // The same key again is refused too, whatever it claims.
    assert_eq!(
        bus.add(later("people")).err().map(|no| no.status().code()),
        Some(409)
    );
    // The first link still serves the kind.
    now(bus.send(Command::new(kn("Person"), "Update", &ck("person.update")))).unwrap();
    assert_eq!(*seen.borrow(), ["people send Person Update person.update "]);
}

/// A link that names itself differently every time it is asked (against the rule of `Keyed`).
struct Changing(Fake, Rc<std::cell::Cell<usize>>);

impl Keyed for Changing {
    fn key(&self) -> &str {
        self.1.set(self.1.get() + 1);
        if self.1.get() == 1 { "first" } else { "second" }
    }
}

impl Dispatch for Changing {
    fn send(&self, command: Command) -> Reply<'_, Applied> {
        self.0.send(command)
    }

    fn page<'a>(&'a self, kind: &'a KindName, query: PageQuery) -> Reply<'a, Page> {
        self.0.page(kind, query)
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        self.0.tree(ask)
    }
}

impl Link for Changing {
    fn kinds(&self) -> Vec<KindName> {
        self.0.kinds()
    }
}

#[test]
fn the_router_reads_the_key_of_a_link_once() {
    let seen = Seen::default();
    let reads = Rc::new(std::cell::Cell::new(0));
    let mut bus = Router::new();
    let inner = Fake {
        key: "unused",
        kind: "Person",
        seen: seen.clone(),
    };
    bus.add(Box::new(Changing(inner, reads.clone()))).unwrap();
    assert_eq!(reads.get(), 1);
    // Its kinds are not stranded: the command still arrives.
    now(bus.send(Command::new(kn("Person"), "Update", &ck("person.update")))).unwrap();
    assert_eq!(seen.borrow().len(), 1);
}

#[test]
fn object_sets_kind_and_record_whatever_the_caller_wrote() {
    let (bus, seen) = router(&[("people", "Person"), ("groups", "Group")]);
    let person = ObjectRef::new(kn("Person"), "p1");

    now(person.execute(
        &bus,
        person
            .command("Update", &ck("person.update"))
            .arg("name", "Ada"),
    ))
    .unwrap();
    // A command written for another kind and record still goes to THIS object.
    let foreign = Command::new(kn("Group"), "Delete", &ck("person.delete")).on("g9");
    now(person.execute(&bus, foreign)).unwrap();
    let group = ObjectRef::new(kn("Group"), "g9");
    let ask = TreeAsk::new(&group, "single-record@1.2.0", 1, Disclosure::default());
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

#[test]
fn the_router_knows_a_kind_by_its_exact_case() {
    let (bus, seen) = router(&[("people", "Person")]);
    let no = now(bus.page(&kn("person"), PageQuery::default())).unwrap_err();
    assert_eq!((no.kind().key(), no.status().code()), ("unknown-kind", 404));
    assert!(seen.borrow().is_empty());
}

#[test]
fn a_tree_ask_starts_at_its_root_object() {
    let root = ObjectRef::new(kn("Task"), "t7");
    let ask = TreeAsk::new(&root, "single-record@1.2.0", 3, Disclosure::default());
    assert_eq!(
        (ask.kind, ask.root.as_str(), ask.after.as_str()),
        (kn("Task"), "t7", "")
    );
    assert_eq!((ask.form.as_str(), ask.depth), ("single-record@1.2.0", 3));
}
