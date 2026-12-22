//! CS-2: the makers of the four combinators build a description with parts through ONE registry.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use fs_kernel_interfaces::module::kinds;
use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use fs_kernel_interfaces::module::{Refusal, Value};
use fs_kernel_interfaces::object::{
    Answer, Answering, Bound, COMBINATORS, Condition, ConditionMaker, ConditionSpec, Dispatch,
    Keyed, Makers, Registry, Router, SPEC_DEPTH_MAX, SPEC_NODES_MAX, register_combinators,
};
use fs_kernel_types::Utc;

struct Says(Answer);

impl Condition for Says {
    fn fulfilled<'a>(&'a self, _bus: &'a dyn Dispatch, _at: Utc) -> Answering<'a> {
        Box::pin(std::future::ready(self.0))
    }
}

/// The leaf `says` with the one argument `it` = yes | no | open.
struct SaysMaker;

impl Keyed for SaysMaker {
    fn key(&self) -> &'static str {
        "says"
    }
}

impl ConditionMaker for SaysMaker {
    fn make(&self, spec: &Bound, _makers: &dyn Makers) -> Result<Box<dyn Condition>, Refusal> {
        let bad = || Refusal::saying(&kinds::BAD_ARGUMENTS, "says takes `it`");
        let [it] = spec.args() else {
            return Err(bad());
        };
        let answer = match (it.path.as_str(), it.text.as_str()) {
            ("it", "yes") => Answer::Yes,
            ("it", "no") => Answer::No,
            ("it", "open") => Answer::Open,
            _ => return Err(bad()),
        };
        if spec.parts().is_empty() {
            Ok(Box::new(Says(answer)))
        } else {
            Err(bad())
        }
    }
}

fn makers() -> Registry<dyn ConditionMaker> {
    let mut makers: Registry<dyn ConditionMaker> = Registry::new();
    register_combinators(&mut makers).expect("four free keys");
    makers.register(Box::new(SaysMaker)).expect("a free key");
    makers
}

fn says(it: &str) -> ConditionSpec {
    let mut s = ConditionSpec::default();
    s.kind = "says".into();
    s.args = vec![Value::new("it", it)];
    s
}

fn node(kind: &str, parts: Vec<ConditionSpec>) -> ConditionSpec {
    let mut s = ConditionSpec::default();
    s.kind = kind.into();
    s.parts = parts;
    s
}

fn make(spec: &ConditionSpec) -> Result<Box<dyn Condition>, Refusal> {
    let makers = makers();
    makers
        .get(&spec.kind)
        .expect("registered")
        .make(&spec.about(&[])?, &makers)
}

fn ask(spec: &ConditionSpec) -> Answer {
    let made = make(spec).expect("builds");
    let bus = Router::new();
    let said = pin!(made.fulfilled(&bus, Utc::from_millis(0)));
    match said.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(answer) => answer,
        Poll::Pending => panic!("these leaves answer at once"),
    }
}

#[test]
fn the_four_keys_are_registered_and_a_module_cannot_bring_its_own() {
    let makers = makers();
    for key in COMBINATORS {
        assert!(makers.get(key).is_some(), "{key}");
    }
    let mut again = makers;
    assert!(
        register_combinators(&mut again).is_err(),
        "the keys are taken"
    );
}

#[test]
fn each_combinator_joins_as_its_object_does() {
    let (y, n, o) = (says("yes"), says("no"), says("open"));
    assert_eq!(ask(&node("all", vec![y.clone(), y.clone()])), Answer::Yes);
    assert_eq!(ask(&node("all", vec![y.clone(), n.clone()])), Answer::No);
    assert_eq!(ask(&node("all", vec![y.clone(), o.clone()])), Answer::Open);
    assert_eq!(ask(&node("any", vec![n.clone(), y.clone()])), Answer::Yes);
    assert_eq!(ask(&node("any", vec![n.clone(), n.clone()])), Answer::No);
    assert_eq!(ask(&node("one", vec![y.clone(), n.clone()])), Answer::Yes);
    assert_eq!(ask(&node("one", vec![y.clone(), y.clone()])), Answer::No);
    assert_eq!(ask(&node("not", vec![n.clone()])), Answer::Yes);
    assert_eq!(ask(&node("not", vec![o])), Answer::Open);
    // Nested, through the same registry: all(not(no), any(no, yes)).
    let nested = node(
        "all",
        vec![node("not", vec![n.clone()]), node("any", vec![n, y])],
    );
    assert_eq!(ask(&nested), Answer::Yes);
}

#[test]
fn a_combinator_refuses_what_it_does_not_take() {
    let y = says("yes");
    for key in COMBINATORS {
        assert!(make(&node(key, Vec::new())).is_err(), "{key} without parts");
        let mut with_arg = node(key, vec![y.clone()]);
        with_arg.args.push(Value::new("n", "2"));
        assert!(make(&with_arg).is_err(), "{key} with an argument");
        let unknown = node(key, vec![node("nobody.knows", Vec::new())]);
        let refused = make(&unknown).err().expect("a part of an unknown kind");
        assert_eq!(
            (
                refused.kind().key(),
                refused.status().code(),
                refused.detail()
            ),
            ("bad-arguments", 400, "unknown-part"),
            "{key}"
        );
        // A broken part refuses the whole description.
        assert!(make(&node(key, vec![says("maybe")])).is_err(), "{key}");
    }
    assert!(
        make(&node("not", vec![y.clone(), y.clone()])).is_err(),
        "not takes one"
    );
    assert!(make(&node("not", vec![y])).is_ok());
}

#[test]
fn a_description_that_did_not_come_through_the_flat_form_is_bounded_too() {
    let chain = |depth: usize| (1..depth).fold(says("yes"), |inner, _| node("not", vec![inner]));
    assert!(make(&chain(SPEC_DEPTH_MAX)).is_ok());
    assert!(make(&chain(SPEC_DEPTH_MAX + 1)).is_err());
    let wide = |n: usize| node("any", (0..n).map(|_| says("no")).collect());
    assert!(make(&wide(SPEC_NODES_MAX - 1)).is_ok());
    assert!(make(&wide(SPEC_NODES_MAX)).is_err());
}

#[test]
fn what_the_flat_form_reads_builds() {
    let pairs = [
        ("c.kind", "all"),
        ("c.1.kind", "says"),
        ("c.1.arg.it", "yes"),
        ("c.2.kind", "not"),
        ("c.2.1.kind", "says"),
        ("c.2.1.arg.it", "no"),
    ];
    let pairs: Vec<Value> = pairs.iter().map(|(p, t)| Value::new(p, t)).collect();
    let spec = ConditionSpec::from_args("c", &pairs)
        .expect("reads")
        .expect("some");
    assert_eq!(ask(&spec), Answer::Yes);
}

/// A maker of one build only: `door.counted` takes one part, counts it into a borrowed number on the stack and asks the
/// lookup it was handed for the part.
struct Counted<'a>(&'a AtomicUsize);

impl Keyed for Counted<'_> {
    fn key(&self) -> &'static str {
        "door.counted"
    }
}

impl ConditionMaker for Counted<'_> {
    fn make(&self, bound: &Bound, makers: &dyn Makers) -> Result<Box<dyn Condition>, Refusal> {
        let unknown = || Refusal::saying(&kinds::BAD_ARGUMENTS, "unknown-part");
        let [part] = bound.parts() else {
            return Err(Refusal::saying(&kinds::BAD_ARGUMENTS, "one part"));
        };
        self.0.fetch_add(1, Ordering::Relaxed);
        makers
            .get(part.kind())
            .ok_or_else(unknown)?
            .make(part, makers)
    }
}

/// A lookup on the stack: a maker of its own, its own combinators, and a borrowed registry with the leaves.
struct Door<'a> {
    counted: Counted<'a>,
    combinators: &'a Registry<dyn ConditionMaker>,
    leaves: &'a Registry<dyn ConditionMaker>,
}

impl Makers for Door<'_> {
    fn get(&self, kind: &str) -> Option<&dyn ConditionMaker> {
        if kind == self.counted.key() {
            return Some(&self.counted);
        }
        self.combinators.get(kind).or_else(|| self.leaves.get(kind))
    }
}

/// Build `spec` through a [`Door`]; also how often its own maker was asked.
fn through_a_door(spec: &ConditionSpec) -> (Result<Box<dyn Condition>, Refusal>, usize) {
    let mut combinators: Registry<dyn ConditionMaker> = Registry::new();
    register_combinators(&mut combinators).expect("four free keys");
    // The module's registry has its leaf and no combinator: a part can only be found through the door.
    let mut leaves: Registry<dyn ConditionMaker> = Registry::new();
    leaves.register(Box::new(SaysMaker)).expect("a free key");
    let asked = AtomicUsize::new(0);
    let door = Door {
        counted: Counted(&asked),
        combinators: &combinators,
        leaves: &leaves,
    };
    let bound = spec.about(&[]).expect("unbound");
    let made = door
        .get(&spec.kind)
        .expect("registered")
        .make(&bound, &door);
    (made, asked.load(Ordering::Relaxed))
}

#[test]
fn a_combinator_asks_the_lookup_it_was_handed_not_a_registry_it_lives_in() {
    let counted = |inner| node("door.counted", vec![inner]);
    let spec = node(
        "all",
        vec![counted(node("not", vec![says("no")])), counted(says("yes"))],
    );
    let (made, asked) = through_a_door(&spec);
    assert!(made.is_ok());
    assert_eq!(asked, 2);
}

#[test]
fn a_kind_the_handed_lookup_does_not_know_still_fails_closed() {
    for key in COMBINATORS {
        let spec = node(key, vec![node("nobody.knows", Vec::new())]);
        let refused = through_a_door(&spec).0.err().expect("unknown part");
        assert_eq!(
            (
                refused.kind().key(),
                refused.status().code(),
                refused.detail()
            ),
            ("bad-arguments", 400, "unknown-part"),
            "{key}"
        );
    }
}

#[test]
fn the_borders_hold_with_a_foreign_lookup() {
    let chain = |depth: usize| (1..depth).fold(says("yes"), |inner, _| node("not", vec![inner]));
    assert!(through_a_door(&chain(SPEC_DEPTH_MAX)).0.is_ok());
    assert!(through_a_door(&chain(SPEC_DEPTH_MAX + 1)).0.is_err());
    let wide = |n: usize| node("any", (0..n).map(|_| says("no")).collect());
    assert!(through_a_door(&wide(SPEC_NODES_MAX - 1)).0.is_ok());
    assert!(through_a_door(&wide(SPEC_NODES_MAX)).0.is_err());
    // The border is checked before the lookup is asked: nothing of a too deep description reaches the own maker.
    let deep = (0..SPEC_DEPTH_MAX).fold(says("yes"), |inner, _| node("door.counted", vec![inner]));
    let (made, asked) = through_a_door(&node("all", vec![deep]));
    assert!(made.is_err());
    assert_eq!(asked, 0);
}
