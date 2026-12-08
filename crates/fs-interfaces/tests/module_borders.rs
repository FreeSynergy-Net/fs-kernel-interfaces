//! What the door and the contract both say, in one place: the wrapper's words, the borders of a `where`, empty refusals.

// These tests read the 0.6 fields of `Refusal`, deprecated since 0.6.4: they hold that the fields answer as before.
#![allow(deprecated)]

use fs_interfaces::module::{
    PageQuery, READ_COMMAND, REVERT_COMMAND, Refusal, START_COMMAND, Value, WATCH_COMMAND,
};
use fs_interfaces::object::{
    ConditionSpec, SPEC_ARGS_MAX, SPEC_DEPTH_MAX, SPEC_NODES_MAX, SPEC_TEXT_MAX,
};

#[test]
fn the_words_of_the_wrapper() {
    assert_eq!(
        [READ_COMMAND, WATCH_COMMAND, REVERT_COMMAND, START_COMMAND],
        ["form.read", "change.watch", "change.revert", "run.start"]
    );
}

fn node(kind: &str, args: Vec<Value>, parts: Vec<ConditionSpec>) -> ConditionSpec {
    let mut spec = ConditionSpec::default();
    spec.kind = kind.into();
    spec.args = args;
    spec.parts = parts;
    spec
}

fn leaf() -> ConditionSpec {
    node("field", Vec::new(), Vec::new())
}

fn chain(depth: usize) -> ConditionSpec {
    (1..depth).fold(leaf(), |part, _| node("not", Vec::new(), vec![part]))
}

fn wide(leaves: usize) -> ConditionSpec {
    node("all", Vec::new(), (0..leaves).map(|_| leaf()).collect())
}

fn args(count: usize) -> ConditionSpec {
    let args = (0..count).map(|i| Value::new(&format!("a{i}"), "1"));
    node("field", args.collect(), Vec::new())
}

fn text(len: usize) -> ConditionSpec {
    let value = Value::new("v", &"x".repeat(len));
    node("field", vec![value], Vec::new())
}

#[test]
#[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
fn a_where_is_refused_at_the_borders_of_the_contract() {
    let filters = vec!["field".to_owned()];
    let admit = |spec| PageQuery::default().only(spec).admit_filter(&filters);
    for fits in [
        chain(SPEC_DEPTH_MAX),
        wide(SPEC_NODES_MAX - 1),
        args(SPEC_ARGS_MAX),
        text(SPEC_TEXT_MAX),
    ] {
        assert!(fits.within_borders());
        assert!(admit(fits).is_ok());
    }
    for beyond in [
        chain(SPEC_DEPTH_MAX + 1),
        wide(SPEC_NODES_MAX),
        args(SPEC_ARGS_MAX + 1),
        text(SPEC_TEXT_MAX + 1),
    ] {
        assert!(!beyond.within_borders());
        let r = admit(beyond).expect_err("beyond a border");
        assert_eq!((r.kind.as_str(), r.status), ("bad-arguments", 400));
    }
}

#[test]
fn a_refusal_that_says_nothing_leaves_as_internal() {
    for broken in [
        Refusal::default(),
        Refusal::of("", 403, "secret"),
        Refusal::of(" ", 403, "secret"),
        Refusal::of("forbidden", 200, "secret"),
        Refusal::of("forbidden", 399, "secret"),
        Refusal::of("forbidden", 600, "secret"),
    ] {
        assert_eq!(broken.or_internal(), Refusal::of("internal", 500, ""));
    }
    for sound in [
        Refusal::of("forbidden", 400, "why"),
        Refusal::of("store", 599, "why"),
    ] {
        assert_eq!(sound.clone().or_internal(), sound);
    }
}
