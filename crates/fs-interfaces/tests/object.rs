//! The object model base contract (`fs_interfaces::object`): registry, three-valued conditions, trail, disclosure, router, parent trait.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use fs_interfaces::module::{Applied, Page, PageQuery};
use fs_interfaces::object::{
    All, Answer, Any, Command, Condition, Disclosure, Dispatch, Frame, Keyed, Link, Node, Not,
    Object, ObjectRef, One, Refused, Registry, Reply, Router, Trail, TreeAsk,
};
use fs_types::Utc;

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

// ---- registry ----

trait Named: Keyed {}
struct Entry(&'static str);
impl Keyed for Entry {
    fn key(&self) -> &str {
        self.0
    }
}
impl Named for Entry {}

#[test]
fn registry_keeps_one_object_per_key_in_key_order() {
    let mut registry: Registry<dyn Named> = Registry::new();
    assert!(registry.is_empty());
    registry.register(Box::new(Entry("b"))).unwrap();
    registry.register(Box::new(Entry("a"))).unwrap();
    assert_eq!(registry.keys().collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(registry.len(), 2);
    assert_eq!(registry.get("a").map(Keyed::key), Some("a"));
    assert!(registry.get("c").is_none());
}

#[test]
fn registry_never_replaces_and_never_takes_an_empty_key() {
    let mut registry: Registry<dyn Named> = Registry::new();
    registry.register(Box::new(Entry("a"))).unwrap();
    assert_eq!(
        registry.register(Box::new(Entry("a"))).err(),
        Some(Refused::Taken("a".into()))
    );
    assert_eq!(
        registry.register(Box::new(Entry(""))).err(),
        Some(Refused::EmptyKey)
    );
    assert_eq!(registry.len(), 1);
}

// ---- answers ----

const Y: Answer = Answer::Yes;
const N: Answer = Answer::No;
const O: Answer = Answer::Open;

#[test]
fn answer_follows_the_kleene_tables() {
    let and = [
        (Y, Y, Y),
        (Y, N, N),
        (Y, O, O),
        (N, Y, N),
        (N, N, N),
        (N, O, N),
        (O, Y, O),
        (O, N, N),
        (O, O, O),
    ];
    for (a, b, want) in and {
        assert_eq!(a.and(b), want, "{a:?} and {b:?}");
    }
    let or = [
        (Y, Y, Y),
        (Y, N, Y),
        (Y, O, Y),
        (N, Y, Y),
        (N, N, N),
        (N, O, O),
        (O, Y, Y),
        (O, N, O),
        (O, O, O),
    ];
    for (a, b, want) in or {
        assert_eq!(a.or(b), want, "{a:?} or {b:?}");
    }
    assert_eq!((Y.not(), N.not(), O.not()), (N, Y, O));
}

// ---- conditions ----

/// A leaf with a fixed answer that counts how often it was asked.
struct Fixed(Answer, Rc<Cell<u32>>);
impl Condition for Fixed {
    fn fulfilled<'a>(
        &'a self,
        _bus: &'a dyn Dispatch,
        _at: Utc,
    ) -> Pin<Box<dyn Future<Output = Answer> + 'a>> {
        self.1.set(self.1.get() + 1);
        Box::pin(async move { self.0 })
    }
}

fn leaves(answers: &[Answer]) -> (Vec<Box<dyn Condition>>, Rc<Cell<u32>>) {
    let asked = Rc::new(Cell::new(0));
    let parts = answers
        .iter()
        .map(|a| Box::new(Fixed(*a, asked.clone())) as Box<dyn Condition>)
        .collect();
    (parts, asked)
}

fn ask(condition: &dyn Condition) -> Answer {
    let bus = Router::default();
    now(condition.fulfilled(&bus, Utc::from_millis(0)))
}

#[test]
fn all_is_and_and_stops_at_the_first_no() {
    for (parts, want) in [
        (vec![Y, Y], Y),
        (vec![Y, O], O),
        (vec![O, N], N),
        (vec![], Y),
    ] {
        assert_eq!(ask(&All(leaves(&parts).0)), want, "{parts:?}");
    }
    let (parts, asked) = leaves(&[N, Y, Y]);
    assert_eq!(ask(&All(parts)), N);
    assert_eq!(asked.get(), 1);
}

#[test]
fn any_is_or_and_stops_at_the_first_yes() {
    for (parts, want) in [
        (vec![N, N], N),
        (vec![N, O], O),
        (vec![O, Y], Y),
        (vec![], N),
    ] {
        assert_eq!(ask(&Any(leaves(&parts).0)), want, "{parts:?}");
    }
    let (parts, asked) = leaves(&[Y, N, N]);
    assert_eq!(ask(&Any(parts)), Y);
    assert_eq!(asked.get(), 1);
}

#[test]
fn one_is_exactly_one() {
    for (parts, want) in [
        (vec![Y, N], Y),
        (vec![N, Y, N], Y),
        (vec![Y, Y], N),
        (vec![N, N], N),
        (vec![Y, O], O),
        (vec![N, O], O),
        (vec![Y, Y, O], N),
        (vec![O, Y, Y], N),
        (vec![], N),
    ] {
        assert_eq!(ask(&One(leaves(&parts).0)), want, "{parts:?}");
    }
}

#[test]
fn not_keeps_open_open() {
    for (part, want) in [(Y, N), (N, Y), (O, O)] {
        let (mut parts, _) = leaves(&[part]);
        assert_eq!(ask(&Not(parts.remove(0))), want);
    }
}

// ---- trail ----

#[test]
fn trail_refuses_the_same_call_and_a_too_deep_one() {
    let trail = Trail::default()
        .enter(Frame::new("a", "1"), 3)
        .and_then(|t| t.enter(Frame::new("b", "1"), 3))
        .unwrap();
    assert_eq!(trail.frames().len(), 2);

    let same = trail.enter(Frame::new("a", "1"), 3).unwrap_err();
    assert_eq!(
        (same.kind.as_str(), same.status, same.detail.as_str()),
        ("loop", 508, "same-call")
    );

    // The same workflow with another input is recursion, allowed up to the limit.
    let deeper = trail.enter(Frame::new("a", "2"), 3).unwrap();
    let deep = deeper.enter(Frame::new("a", "3"), 3).unwrap_err();
    assert_eq!(
        (deep.kind.as_str(), deep.detail.as_str()),
        ("loop", "too-deep")
    );

    assert!(Trail::default().enter(Frame::new("a", "1"), 0).is_err());
    assert_eq!(Trail::from_frames(trail.frames().to_vec()), trail);
}

// ---- disclosure ----

#[test]
fn disclosure_gives_only_what_both_allow() {
    let owner = Disclosure::only(["name", "email"]);
    let form = Disclosure::only(["name", "phone"]);
    let given = owner.meet(&form);
    assert!(given.shows("name"));
    assert!(!given.shows("email") && !given.shows("phone"));
    assert_eq!(given, form.meet(&owner));

    assert_eq!(Disclosure::everything().meet(&form), form);
    assert_eq!(owner.meet(&Disclosure::everything()), owner);
    assert!(
        Disclosure::everything()
            .meet(&Disclosure::everything())
            .shows("x")
    );
}

#[test]
fn disclosure_default_gives_nothing() {
    let nothing = Disclosure::default();
    assert!(!nothing.shows("name"));
    assert!(!nothing.meet(&Disclosure::everything()).shows("name"));
    assert!(!TreeAsk::default().asked.shows("name"));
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

#[test]
fn command_builder_fills_the_wire_form() {
    let trail = Trail::default().enter(Frame::new("w", "1"), 4).unwrap();
    let command = Command::new("Person", "Update", "person.update")
        .on("p1")
        .arg("name", "Ada")
        .under(trail.clone());
    assert_eq!(command.what.command, "person.update");
    assert_eq!(command.what.record.as_deref(), Some("p1"));
    assert_eq!(command.what.args.len(), 1);
    assert_eq!(
        (
            command.what.args[0].path.as_str(),
            command.what.args[0].text.as_str()
        ),
        ("name", "Ada")
    );
    assert_eq!(command.trail, trail);
    assert!(command.what.expect.is_none() && command.what.step.is_none());
}
