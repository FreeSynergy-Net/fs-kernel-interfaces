//! The object model base contract (`fs_interfaces::object`): where profiles come from besides the store
//! (`ProfileSubject::shipped`), what a stored condition is asked about (`ConditionSpec::about`), and the argument
//! names of the package commands.

// These tests read the 0.6 fields of `Refusal`, deprecated since 0.6.4: they hold that the fields answer as before.
#![allow(deprecated)]
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_interfaces::module::{Refusal, Value};
use fs_interfaces::object::{
    ABOUT, ABOUT_KIND, ABOUT_RECORD, ARG_DIGEST, ARG_SOURCE, ARG_TRANSACTION, ARG_VERSION, Bound,
    ConditionSpec, Keyed, Node, ProfileSubject, Reply,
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

fn leaf(kind: &str, args: &[(&str, &str)]) -> ConditionSpec {
    let mut spec = ConditionSpec::default();
    spec.kind = kind.into();
    spec.args = args.iter().map(|(p, t)| Value::new(p, t)).collect();
    spec
}

fn all(parts: Vec<ConditionSpec>) -> ConditionSpec {
    let mut spec = ConditionSpec::default();
    spec.kind = "all".into();
    spec.parts = parts;
    spec
}

fn kind_of(refused: Result<Bound, Refusal>) -> String {
    refused.expect_err("refused").kind
}

// ---- ProfileSubject::shipped ----

struct Plain;
impl Keyed for Plain {
    fn key(&self) -> &'static str {
        "settings"
    }
}
impl ProfileSubject for Plain {
    fn check(&self, _profile: &Node) -> Result<(), Refusal> {
        Ok(())
    }
}

struct Run;
impl Keyed for Run {
    fn key(&self) -> &'static str {
        "run"
    }
}
impl ProfileSubject for Run {
    fn check(&self, _profile: &Node) -> Result<(), Refusal> {
        Ok(())
    }
    fn shipped(&self) -> Reply<'_, Vec<Node>> {
        Box::pin(async {
            Ok(vec![
                Node::new("Profile", "sealed"),
                Node::new("Profile", "session"),
            ])
        })
    }
}

#[test]
fn a_subject_brings_no_profiles_unless_it_says_so() {
    assert_eq!(now(Plain.shipped()).expect("read").len(), 0);
}

#[test]
fn a_subject_brings_its_own_profiles_by_name() {
    let subject: &dyn ProfileSubject = &Run;
    let shipped = now(subject.shipped()).expect("read");
    let names: Vec<&str> = shipped.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(names, ["sealed", "session"]);
    assert!(shipped.iter().all(|n| n.kind == "Profile"));
}

// ---- ConditionSpec::about ----

#[test]
fn every_leaf_learns_what_it_is_asked_about_and_a_combinator_hands_it_down() {
    let stored = all(vec![
        leaf("giver.in_group", &[("group", "ours")]),
        all(vec![leaf("result.attested", &[])]),
    ]);
    let giver = Value::new("about.giver", "urn:uuid:1");
    let asked = stored.about(std::slice::from_ref(&giver)).expect("bound");

    assert!(
        asked.facts().is_empty(),
        "a combinator keeps no fact itself"
    );
    assert_eq!(asked.args(), []);
    let first = &asked.parts()[0];
    assert_eq!(first.kind(), "giver.in_group");
    assert_eq!(
        first.args(),
        [Value::new("group", "ours")],
        "no fact among the arguments"
    );
    assert_eq!(first.facts(), std::slice::from_ref(&giver));
    assert_eq!(first.fact("about.giver"), Some("urn:uuid:1"));
    assert_eq!(first.fact("about.run"), None);
    assert_eq!(asked.parts()[1].parts()[0].facts(), [giver]);
    assert!(!stored.is_bound(), "the stored description is unchanged");
}

#[test]
fn a_stored_condition_that_fixes_what_it_is_asked_about_is_refused() {
    let about_alice = all(vec![leaf("giver.in_group", &[("about.giver", "alice")])]);
    assert!(about_alice.is_bound());
    let bob = [Value::new("about.giver", "bob")];
    assert_eq!(kind_of(about_alice.about(&bob)), "bad-arguments");
    // also with no facts at all; what was asked once is a `Bound` and cannot be asked again
    assert_eq!(kind_of(about_alice.about(&[])), "bad-arguments");
}

#[test]
fn a_fact_has_the_prefix_a_name_and_comes_once() {
    let stored = leaf("run.sealed", &[]);
    for facts in [
        vec![Value::new("run", "r1")],
        vec![Value::new(ABOUT, "r1")],
        vec![Value::new("About.run", "r1")],
        vec![Value::new("about.run", "r1"), Value::new("about.run", "r2")],
    ] {
        assert_eq!(kind_of(stored.about(&facts)), "bad-arguments", "{facts:?}");
    }
    let none = stored.about(&[]).expect("nothing to add");
    assert_eq!(none.facts(), []);
}

/// The rule before every `make`: a description from a store goes through `about`, also with nothing to say.
#[test]
fn asked_about_nothing_a_stored_condition_passes_only_when_it_fixes_nothing() {
    let clean = all(vec![leaf("work.complete", &[("task", "t1")])]);
    let asked = clean.about(&[]).expect("passes");
    assert_eq!(asked.parts()[0].args(), clean.parts[0].args);
    assert_eq!(asked.parts()[0].facts(), []);

    let deep = all(vec![all(vec![leaf(
        "giver.in_group",
        &[("group", "ours"), ("about.giver", "alice")],
    )])]);
    assert_eq!(kind_of(deep.about(&[])), "bad-arguments");
}

// ---- package commands ----

#[test]
fn the_argument_names_of_the_package_commands_are_fixed() {
    assert_eq!(
        [ARG_VERSION, ARG_DIGEST, ARG_SOURCE, ARG_TRANSACTION],
        ["version", "digest", "source", "transaction"]
    );
}

#[test]
fn the_commit_and_the_running_question_are_command_keys_of_their_own() {
    let list = include_str!("../data/capabilities.txt");
    let keys: Vec<&str> = list
        .lines()
        .filter_map(|l| l.split(" | ").next())
        .filter(|k| k.starts_with("package."))
        .collect();
    assert_eq!(
        keys,
        [
            "package.install",
            "package.update",
            "package.uninstall",
            "package.restore",
            "package.commit",
            "package.running",
            "package.state"
        ]
    );
}

#[test]
fn the_facts_about_one_object_are_named_once_and_pass_as_facts() {
    assert_eq!([ABOUT_RECORD, ABOUT_KIND], ["about.record", "about.kind"]);
    let asked = leaf("task.keyword", &[("keyword", "garden")])
        .about(&[
            Value::new(ABOUT_RECORD, "t1"),
            Value::new(ABOUT_KIND, "Task"),
        ])
        .expect("bound");
    assert_eq!((asked.args().len(), asked.facts().len()), (1, 2));
    assert_eq!(asked.fact(ABOUT_RECORD), Some("t1"));
}
