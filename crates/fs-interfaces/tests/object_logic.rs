//! The object model base contract (`fs_interfaces::object`): the registry and the three-valued conditions.

use std::cell::Cell;
use std::future::Future;
use std::pin::{Pin, pin};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use fs_interfaces::object::{
    All, Answer, Any, Condition, Dispatch, Keyed, Not, One, Refused, Registry, Router,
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
