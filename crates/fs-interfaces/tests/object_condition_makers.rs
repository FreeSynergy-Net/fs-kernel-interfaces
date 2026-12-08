//! CS-2: the makers of the four combinators build a description with parts through ONE registry.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_interfaces::module::{Refusal, Value};
use fs_interfaces::object::{
    Answer, Answering, COMBINATORS, Condition, ConditionMaker, ConditionSpec, Dispatch, Keyed,
    Registry, Router, SPEC_DEPTH_MAX, SPEC_NODES_MAX, register_combinators,
};
use fs_types::Utc;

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
    fn make(
        &self,
        spec: &ConditionSpec,
        _makers: &Registry<dyn ConditionMaker>,
    ) -> Result<Box<dyn Condition>, Refusal> {
        let bad = || Refusal::of("bad-arguments", 400, "says takes `it`");
        let [it] = spec.args.as_slice() else {
            return Err(bad());
        };
        let answer = match (it.path.as_str(), it.text.as_str()) {
            ("it", "yes") => Answer::Yes,
            ("it", "no") => Answer::No,
            ("it", "open") => Answer::Open,
            _ => return Err(bad()),
        };
        if spec.parts.is_empty() {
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
        .make(spec, &makers)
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
        assert_eq!(refused.kind, "unknown-kind", "{key}");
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
    assert_eq!(ask(&spec.about(&[]).expect("unbound")), Answer::Yes);
}
