//! The five generic record leaves answer from the facts they are asked about, and only from them.
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_kernel_interfaces::module::{Applied, Page, PageQuery, Refusal, Value, kinds};
use fs_kernel_interfaces::object::{
    Answer, Command, ConditionMaker, ConditionSpec, Dispatch, FACT_ANCHOR, FACT_SENDER_KIND,
    KindName, Node, RECORD_LEAVES, Registry, Reply, TreeAsk, anchor_ref_fact, field_fact,
    register_combinators, register_record_leaves,
};
use fs_kernel_types::Utc;

/// A bus that refuses everything: the leaves must answer without it.
struct Denied;

impl Dispatch for Denied {
    fn send(&self, _: Command) -> Reply<'_, Applied> {
        Box::pin(async { Err(Refusal::saying(&kinds::FORBIDDEN, "denied")) })
    }
    fn page<'a>(&'a self, _: &'a KindName, _: PageQuery) -> Reply<'a, Page> {
        Box::pin(async { Err(Refusal::saying(&kinds::FORBIDDEN, "denied")) })
    }
    fn tree(&self, _: TreeAsk) -> Reply<'_, Node> {
        Box::pin(async { Err(Refusal::saying(&kinds::FORBIDDEN, "denied")) })
    }
}

fn makers() -> Registry<dyn ConditionMaker> {
    let mut makers: Registry<dyn ConditionMaker> = Registry::new();
    register_combinators(&mut makers).expect("four free keys");
    register_record_leaves(&mut makers).expect("five free keys");
    makers
}

fn spec(kind: &str, args: &[(&str, &str)]) -> ConditionSpec {
    let mut s = ConditionSpec::default();
    s.kind = kind.into();
    s.args = args.iter().map(|(p, t)| Value::new(p, t)).collect();
    s
}

fn facts(of: &[(&str, &str)]) -> Vec<Value> {
    of.iter().map(|(p, t)| Value::new(p, t)).collect()
}

fn answer(spec: &ConditionSpec, given: &[Value]) -> Result<Answer, Refusal> {
    let makers = makers();
    let bound = spec.about(given)?;
    let condition = makers
        .get(spec.kind.as_str())
        .expect("registered")
        .make(&bound, &makers)?;
    let bus = Denied;
    let mut future = pin!(condition.fulfilled(&bus, Utc::from_millis(0)));
    let mut cx = Context::from_waker(Waker::noop());
    match future.as_mut().poll(&mut cx) {
        Poll::Ready(answer) => Ok(answer),
        Poll::Pending => panic!("a leaf never waits"),
    }
}

#[test]
fn the_five_keys_are_registered() {
    let makers = makers();
    for key in RECORD_LEAVES {
        assert!(makers.get(key).is_some(), "{key}");
    }
}

#[test]
fn field_present_reads_the_named_state_only() {
    let rule = spec("field.present", &[("name", "title"), ("of", "proposed")]);
    let stored = field_fact("stored", "title");
    let proposed = field_fact("proposed", "title");
    assert_eq!(
        answer(&rule, &facts(&[(&proposed, "Soup")])).unwrap(),
        Answer::Yes
    );
    assert_eq!(
        answer(&rule, &facts(&[(&proposed, "  ")])).unwrap(),
        Answer::No
    );
    // the other state does not count; no fact is Open (fail closed)
    assert_eq!(
        answer(&rule, &facts(&[(&stored, "Soup")])).unwrap(),
        Answer::Open
    );
}

#[test]
fn field_at_least_compares_whole_numbers() {
    let rule = spec(
        "field.at-least",
        &[("name", "servings"), ("of", "proposed"), ("min", "1")],
    );
    let fact = field_fact("proposed", "servings");
    assert_eq!(answer(&rule, &facts(&[(&fact, "4")])).unwrap(), Answer::Yes);
    assert_eq!(answer(&rule, &facts(&[(&fact, "0")])).unwrap(), Answer::No);
    assert_eq!(
        answer(&rule, &facts(&[(&fact, "many")])).unwrap(),
        Answer::Open
    );
    assert_eq!(answer(&rule, &[]).unwrap(), Answer::Open);
}

#[test]
fn field_not_equal_refuses_the_named_value() {
    let rule = spec(
        "field.not-equal",
        &[("name", "locked"), ("of", "stored"), ("value", "yes")],
    );
    let fact = field_fact("stored", "locked");
    assert_eq!(
        answer(&rule, &facts(&[(&fact, "no")])).unwrap(),
        Answer::Yes
    );
    assert_eq!(
        answer(&rule, &facts(&[(&fact, "yes")])).unwrap(),
        Answer::No
    );
}

#[test]
fn the_anchor_and_the_sender_come_from_their_facts() {
    let anchor = spec("record.is-anchor", &[]);
    assert_eq!(
        answer(&anchor, &facts(&[(FACT_ANCHOR, "yes")])).unwrap(),
        Answer::Yes
    );
    assert_eq!(
        answer(&anchor, &facts(&[(FACT_ANCHOR, "no")])).unwrap(),
        Answer::No
    );
    assert_eq!(answer(&anchor, &[]).unwrap(), Answer::Open);
    let person = spec("sender.is-person", &[]);
    assert_eq!(
        answer(&person, &facts(&[(FACT_SENDER_KIND, "person")])).unwrap(),
        Answer::Yes
    );
    assert_eq!(
        answer(&person, &facts(&[(FACT_SENDER_KIND, "ai")])).unwrap(),
        Answer::No
    );
    assert_eq!(answer(&person, &[]).unwrap(), Answer::Open);
}

#[test]
fn the_anchor_by_a_reference_field_reads_the_resolved_fact() {
    let rule = spec("record.is-anchor", &[("field", "describes")]);
    let fact = anchor_ref_fact("describes");
    assert_eq!(
        answer(&rule, &facts(&[(&fact, "yes")])).unwrap(),
        Answer::Yes
    );
    assert_eq!(answer(&rule, &facts(&[(&fact, "no")])).unwrap(), Answer::No);
    // unresolvable (field absent, not a reference, target unknown): Open, fail closed
    assert_eq!(answer(&rule, &[]).unwrap(), Answer::Open);
    assert_eq!(
        answer(&rule, &facts(&[(&fact, "maybe")])).unwrap(),
        Answer::Open
    );
    // the plain anchor fact does not answer for a field; another field's fact neither
    assert_eq!(
        answer(&rule, &facts(&[(FACT_ANCHOR, "yes")])).unwrap(),
        Answer::Open
    );
    let other = anchor_ref_fact("owner");
    assert_eq!(
        answer(&rule, &facts(&[(&other, "yes")])).unwrap(),
        Answer::Open
    );
    // without `field` nothing changes: the reference fact is ignored
    let plain = spec("record.is-anchor", &[]);
    assert_eq!(
        answer(&plain, &facts(&[(&fact, "yes")])).unwrap(),
        Answer::Open
    );
    // a not over it is "me is never deleted"
    let mut not = spec("not", &[]);
    not.parts = vec![rule];
    assert_eq!(answer(&not, &facts(&[(&fact, "yes")])).unwrap(), Answer::No);
    assert_eq!(answer(&not, &[]).unwrap(), Answer::Open);
}

#[test]
fn a_not_over_the_anchor_is_me_is_never_deleted() {
    let mut rule = spec("not", &[]);
    rule.parts = vec![spec("record.is-anchor", &[])];
    assert_eq!(
        answer(&rule, &facts(&[(FACT_ANCHOR, "yes")])).unwrap(),
        Answer::No
    );
    assert_eq!(
        answer(&rule, &facts(&[(FACT_ANCHOR, "no")])).unwrap(),
        Answer::Yes
    );
}

#[test]
fn wrong_arguments_are_refused_when_the_rule_is_built() {
    for rule in [
        spec("field.present", &[("name", "t")]), // `of` missing
        spec("field.present", &[("name", "t"), ("of", "later")]), // unknown state
        spec(
            "field.present",
            &[("name", "t"), ("of", "stored"), ("x", "1")],
        ), // unknown argument
        spec(
            "field.at-least",
            &[("name", "n"), ("of", "stored"), ("min", "a")],
        ), // not a number
        spec("record.is-anchor", &[("of", "stored")]), // takes only `field`
        spec("record.is-anchor", &[("field", "a"), ("field", "b")]), // twice
    ] {
        let found = answer(&rule, &[]).expect_err("refused");
        assert_eq!(found.status().code(), 400, "{rule:?}");
    }
}

#[test]
fn a_stored_rule_never_says_what_it_is_about() {
    // a forged `about.` argument in a stored condition is refused by `ConditionSpec::about`
    let rule = spec(
        "field.present",
        &[
            ("name", "t"),
            ("of", "stored"),
            ("about.stored.field.t", "x"),
        ],
    );
    assert_eq!(
        answer(&rule, &[]).expect_err("refused").status().code(),
        400
    );
}
