//! The object model base contract (`fs_interfaces::object`): the link mode as data (`LinkPlan`, `Way`).

// These tests read the 0.6 fields of `Refusal`, deprecated since 0.6.4: they hold that the fields answer as before.
#![allow(deprecated)]
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{
    Keyed, LINKED, LinkPlan, PLAN_PARTS_MAX, PLAN_TEXT_MAX, PLAN_WAYS_MAX, PROCESS, Registry,
    Reply, Way,
};

fn now<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("a way of this test answers at once"),
    }
}

fn open(plan: &LinkPlan, part: &str, ways: &Registry<dyn Way<str>>) -> Result<Box<str>, Refusal> {
    now(plan.open(part, ways))
}

/// A way that makes the text "`<way>:<part>`", or refuses every part.
struct Made(&'static str, bool);

impl Keyed for Made {
    fn key(&self) -> &str {
        self.0
    }
}

impl Way<str> for Made {
    fn open<'a>(&'a self, part: &'a str) -> Reply<'a, Box<str>> {
        Box::pin(async move {
            if self.1 {
                Ok(format!("{}:{part}", self.0).into())
            } else {
                Err(Refusal::of("not-installed", 404, part))
            }
        })
    }
}

fn build(ways: &[(&'static str, bool)]) -> Registry<dyn Way<str>> {
    let mut registry: Registry<dyn Way<str>> = Registry::new();
    for (word, works) in ways {
        registry
            .register(Box::new(Made(word, *works)))
            .expect("a free key");
    }
    registry
}

fn refused(text: &str) -> String {
    let no = LinkPlan::read(text).expect_err("no plan");
    assert_eq!((no.kind.as_str(), no.status), ("bad-arguments", 400));
    no.detail
}

#[test]
fn a_manifest_without_the_value_reaches_every_part_as_a_process() {
    let plan = LinkPlan::default();
    assert_eq!(plan, LinkPlan::read("").expect("the empty plan"));
    assert_eq!(plan.ways_of("net.freesynergy.person"), [PROCESS]);
    assert_eq!(plan.to_text(), "*=process");
}

#[test]
fn a_part_has_its_own_line_or_the_line_of_every_part() {
    let plan = LinkPlan::read("scene=linked,process  *=linked\n a.b-c_d=process").expect("a plan");
    assert_eq!(plan.ways_of("scene"), [LINKED, PROCESS]);
    assert_eq!(plan.ways_of("a.b-c_d"), [PROCESS]);
    assert_eq!(plan.ways_of("anything.else"), [LINKED]);
    let text = plan.to_text();
    assert_eq!(text, "*=linked a.b-c_d=process scene=linked,process");
    assert_eq!(LinkPlan::read(&text).expect("its own text"), plan);
}

#[test]
fn the_first_accepted_way_the_build_has_is_taken() {
    let plan = LinkPlan::read("scene=linked,process").expect("a plan");
    let both = build(&[(LINKED, true), (PROCESS, true)]);
    assert_eq!(&*open(&plan, "scene", &both).expect("made"), "linked:scene");
    assert_eq!(
        &*open(&plan, "other", &both).expect("made"),
        "process:other"
    );
    let split_only = build(&[(PROCESS, true)]);
    assert_eq!(
        &*open(&plan, "scene", &split_only).expect("made"),
        "process:scene"
    );
    assert_eq!(
        plan.way_in("scene", &split_only).expect("a way").key(),
        PROCESS
    );
}

#[test]
fn a_build_without_an_accepted_way_refuses_the_part_by_name() {
    let plan = LinkPlan::read("scene=linked").expect("a plan");
    let one_process_only = build(&[(LINKED, true)]);
    let no = open(&plan, "store", &one_process_only).expect_err("process is not in the build");
    assert_eq!(
        (no.kind.as_str(), no.status, no.detail.as_str()),
        ("no-link-way", 501, "store")
    );
    let no =
        open(&plan, "scene", &build(&[(PROCESS, true)])).expect_err("linked is not in the build");
    assert_eq!(
        (no.kind.as_str(), no.detail.as_str()),
        ("no-link-way", "scene")
    );
}

#[test]
fn a_way_that_fails_is_the_refusal_and_no_second_way_is_tried() {
    let plan = LinkPlan::read("scene=linked,process").expect("a plan");
    let no = open(&plan, "scene", &build(&[(LINKED, false), (PROCESS, true)]))
        .expect_err("linked is in the build and cannot open the part");
    assert_eq!((no.kind.as_str(), no.status), ("not-installed", 404));
}

#[test]
fn a_plan_that_cannot_stand_is_refused_as_a_whole() {
    for (text, why) in [
        ("scene", "without `=`"),
        ("scene=linked scene=process", "a part twice"),
        ("*=linked *=process", "`*` twice"),
        ("=linked", "no part word"),
        ("sce/ne=linked", "no part word"),
        ("sc\u{e9}ne=linked", "no part word"),
        ("scene=", "no way word"),
        ("scene=linked,", "no way word"),
        ("scene=Linked", "no way word"),
        ("scene=a=b", "no way word"),
        ("scene=linked,linked", "a way twice"),
    ] {
        assert!(refused(text).contains(why), "{text}: {}", refused(text));
    }
    let ways = |n: usize| {
        (0..n)
            .map(|i| format!("w{i}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    assert!(LinkPlan::read(&format!("p={}", ways(PLAN_WAYS_MAX))).is_ok());
    assert!(refused(&format!("p={}", ways(PLAN_WAYS_MAX + 1))).contains("more ways"));
    let parts = |n: usize| {
        (0..n)
            .map(|i| format!("p{i}=linked"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert!(LinkPlan::read(&parts(PLAN_PARTS_MAX)).is_ok());
    assert!(refused(&parts(PLAN_PARTS_MAX + 1)).contains("more parts"));
    assert!(LinkPlan::read(&" ".repeat(PLAN_TEXT_MAX)).is_ok());
    assert!(refused(&" ".repeat(PLAN_TEXT_MAX + 1)).contains("longer"));
}

#[test]
fn a_refusal_never_shows_the_text_of_the_plan() {
    assert!(!refused("secret-part").contains("secret"));
}
