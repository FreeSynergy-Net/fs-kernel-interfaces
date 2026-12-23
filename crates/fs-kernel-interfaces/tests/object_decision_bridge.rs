//! The bridge between `Condition` and the decision standard: neither adapter changes an answer, and neither ever turns
//! silence, waiting or unreadable facts into a yes.

mod decision_bridge;

use decision_bridge::{Built, Found, Part, Reads, Shape, all, any, now, waiting, world};
use fs_kernel_interfaces::decision::{
    self as rules, Abstain, Decide, DecideAsync, Ready, Ruling, Why,
};
use fs_kernel_interfaces::object::{
    Answer, Answering, CheckedName, Condition, ConditionAsk, Dispatch, Fulfilled, Fulfils, Judged,
    Unfulfilled,
};
use fs_kernel_types::Utc;

/// A leaf with a fixed answer.
struct Says(Answer);

impl Condition for Says {
    fn fulfilled<'a>(&'a self, _: &'a dyn Dispatch, _: Utc) -> Answering<'a> {
        Box::pin(async move { self.0 })
    }
}

fn answer(condition: &dyn Condition) -> Answer {
    let bus = world(Found::Refused);
    now(condition.fulfilled(&bus, Utc::from_millis(0)))
}

const ANSWERS: [Answer; 3] = [Answer::Yes, Answer::No, Answer::Open];

#[test]
fn there_and_back_a_condition_answers_as_before() {
    for a in ANSWERS {
        assert_eq!(answer(&Fulfils(Judged(Says(a)))), a);
        for b in ANSWERS {
            for (shape, want) in [(all as Shape, a.and(b)), (any, a.or(b))] {
                let pair = move || -> Vec<Part> { vec![Box::new(Says(a)), Box::new(Says(b))] };
                assert_eq!(answer(&Fulfils(Judged(Built(shape, pair)))), want);
                // The same pair through the combinator of the contract alone: the answer the adapters must not change.
                assert_eq!(answer(shape(pair()).as_ref()), want);
            }
            let judged = || vec![Judged(Says(a)), Judged(Says(b))];
            let and = rules::All::of(judged()).expect("parts");
            let or = rules::Any::of(judged()).expect("parts");
            assert_eq!(answer(&Fulfils(and)), a.and(b), "{a:?} and {b:?}");
            assert_eq!(answer(&Fulfils(or)), a.or(b), "{a:?} or {b:?}");
        }
        assert_eq!(answer(&Fulfils(rules::Not(Judged(Says(a))))), a.not());
    }
}

/// A rule that answers what it was built with.
struct Rules(Ruling<Fulfilled, Unfulfilled>);

impl<G: ?Sized> Decide<G> for Rules {
    type Yes = Fulfilled;
    type No = Unfulfilled;

    fn decide(&self, _: &G) -> Ruling<Fulfilled, Unfulfilled> {
        self.0.clone()
    }
}

fn four() -> [Ruling<Fulfilled, Unfulfilled>; 4] {
    [
        Ruling::Yes(Fulfilled),
        Ruling::No(Unfulfilled),
        Ruling::Nothing,
        waiting(),
    ]
}

#[test]
fn only_a_yes_fulfils_and_silence_grants_nothing() {
    let want = [Answer::Yes, Answer::No, Answer::Open, Answer::Open];
    for (ruling, want) in four().into_iter().zip(want) {
        assert_eq!(answer(&Fulfils(Ready(Rules(ruling)))), want);
    }
    let silent = Fulfils(Abstain::<Fulfilled, Unfulfilled>::new());
    assert_eq!(answer(&silent), Answer::Open);
    let gate = all(vec![Box::new(Says(Answer::Yes)), Box::new(silent)]);
    assert_eq!(answer(gate.as_ref()), Answer::Open);
}

#[test]
fn the_four_by_four_table_keeps_the_logic_of_the_conditions() {
    for left in four() {
        for right in four() {
            let (a, b) = (left.answer(), right.answer());
            let pair = || vec![Ready(Rules(left.clone())), Ready(Rules(right.clone()))];
            let and = Fulfils(rules::All::of(pair()).expect("parts"));
            let or = Fulfils(rules::Any::of(pair()).expect("parts"));
            assert_eq!(answer(&and), a.and(b), "{left:?} and {right:?}");
            assert_eq!(answer(&or), a.or(b), "{left:?} or {right:?}");
        }
    }
}

#[test]
fn a_judged_condition_is_never_silent_and_a_boxed_one_can_be_judged() {
    let bus = world(Found::Refused);
    let ask = ConditionAsk::new(&bus, Utc::from_millis(7));
    for (a, want) in
        ANSWERS
            .into_iter()
            .zip([Ruling::Yes(Fulfilled), Ruling::No(Unfulfilled), waiting()])
    {
        let boxed: Box<Judged<dyn Condition + Send + Sync>> = Box::new(Judged(Says(a)));
        assert_eq!(now(boxed.decide_async(&ask)), want);
    }
    assert_eq!(Unfulfilled.kind().key(), "condition-not-met");
    assert_eq!(Unfulfilled.kind().status().code(), 409);
    assert_eq!(Unfulfilled.code().as_str(), "condition-not-met");
}

/// A leaf that says yes only through the link and at the time it was given.
struct SameAsk;

impl Condition for SameAsk {
    fn fulfilled<'a>(&'a self, bus: &'a dyn Dispatch, at: Utc) -> Answering<'a> {
        Box::pin(async move {
            if at != Utc::from_millis(7) {
                return Answer::No;
            }
            Reads.fulfilled(bus, at).await
        })
    }
}

#[test]
fn both_adapters_hand_on_the_link_and_the_time() {
    let bus = world(Found::Total(1));
    let there_and_back = Fulfils(Judged(SameAsk));
    assert_eq!(
        now(there_and_back.fulfilled(&bus, Utc::from_millis(7))),
        Answer::Yes
    );
    assert_eq!(
        now(there_and_back.fulfilled(&bus, Utc::from_millis(8))),
        Answer::No
    );
}
