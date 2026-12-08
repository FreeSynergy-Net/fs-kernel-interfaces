//! The combinators over the 4x4 table of rulings, asked as `Decide` and as `DecideAsync`.

mod common;
#[path = "common/rules.rs"]
mod rules;

use common::Denied;

use std::sync::atomic::{AtomicUsize, Ordering};

use fs_kernel_decision::{
    Abstain, All, Any, Both, Decide, DecideAsync, Either, FirstSays, Not, Ready, Ruling, Then, Why,
};
use fs_types::TypeProblem;
use rules::{R, Says, both_ways, four, waits};

const NO: Denied = Denied("no-rule");
const OTHER: Denied = Denied("other");

#[test]
fn all_and_any_fold_the_table_and_stop_early() {
    let asked = AtomicUsize::new(0);
    for left in four() {
        for right in four() {
            let parts = || vec![Says(left.clone(), &asked), Says(right.clone(), &asked)];
            let (got, count) = both_ways(&All::of(parts()).unwrap(), &asked);
            let wanted = left
                .clone()
                .map_yes(|y| vec![y])
                .and(right.clone().map_yes(|y| vec![y]), |a, b| [a, b].concat());
            assert_eq!(got, wanted);
            assert_eq!(count, if matches!(left, Ruling::No(_)) { 1 } else { 2 });

            let (got, count) = both_ways(&Any::of(parts()).unwrap(), &asked);
            assert_eq!(
                got.answer(),
                left.clone().or(right.clone(), |a, _| a).answer()
            );
            assert_eq!(
                got == Ruling::Nothing,
                left == Ruling::Nothing && right == Ruling::Nothing
            );
            assert_eq!(count, if matches!(left, Ruling::Yes(_)) { 1 } else { 2 });
        }
    }
}

#[test]
fn all_keeps_results_in_order_and_any_every_reason() {
    let asked = AtomicUsize::new(0);
    let yes = |n| Says(R::Yes(n), &asked);
    let (got, _) = both_ways(&All::of(vec![yes(1), yes(2), yes(3)]).unwrap(), &asked);
    assert_eq!(got, Ruling::Yes(vec![1, 2, 3]));

    let no = |why| Says(R::No(why), &asked);
    let parts = vec![no(NO), no(OTHER), no(Denied("third"))];
    let (got, _) = both_ways(&Any::of(parts).unwrap(), &asked);
    let Ruling::No(reasons) = got else {
        panic!("a no")
    };
    let all: Vec<_> = reasons.iter().map(|r| r.0).collect();
    assert_eq!(all, ["no-rule", "other", "third"]);
    assert_eq!(reasons.code(), NO.code());
    assert_eq!(reasons.kind().key(), "forbidden");
}

#[test]
fn empty_lists_are_refused() {
    let none = || Vec::<Says>::new();
    assert_eq!(All::of(none()).err(), Some(TypeProblem::Empty));
    assert_eq!(Any::of(none()).err(), Some(TypeProblem::Empty));
    assert_eq!(FirstSays::of(none()).err(), Some(TypeProblem::Empty));
}

#[test]
fn both_needs_two_yes_and_does_not_ask_after_a_no() {
    let asked = AtomicUsize::new(0);
    for left in four() {
        for right in four() {
            let rule = Both(Says(left.clone(), &asked), Says(right.clone(), &asked));
            let (got, count) = both_ways(&rule, &asked);
            let wanted: Ruling<(u8, u8), Either<Denied, Denied>> = match (&left, &right) {
                (Ruling::No(n), _) => Ruling::No(Either::First(Denied(n.0))),
                (_, Ruling::No(n)) => Ruling::No(Either::Second(Denied(n.0))),
                (Ruling::Yes(a), Ruling::Yes(b)) => Ruling::Yes((*a, *b)),
                (Ruling::NotYet(p), _) | (_, Ruling::NotYet(p)) => Ruling::NotYet(p.clone()),
                _ => Ruling::Nothing,
            };
            assert_eq!(got, wanted);
            assert_eq!(count, if matches!(left, Ruling::No(_)) { 1 } else { 2 });
        }
    }
}

#[test]
fn not_turns_yes_and_no_and_nothing_else() {
    let asked = AtomicUsize::new(0);
    let not = |r| both_ways(&Not(Says(r, &asked)), &asked).0;
    assert_eq!(not(R::No(NO)), Ruling::Yes(NO));
    assert_eq!(not(R::Nothing), Ruling::Nothing);
    assert_eq!(not(R::NotYet(waits("a"))), Ruling::NotYet(waits("a")));
    let Ruling::No(contrary) = not(R::Yes(7)) else {
        panic!("a no")
    };
    assert_eq!(contrary.held(), &7);
    assert_eq!(contrary.kind().key(), "condition-held");
    assert_eq!(contrary.kind().status().code(), 409);
    assert_eq!(contrary.code().to_string(), "condition-held");
    for ruling in four() {
        let twice = Not(Not(Says(ruling.clone(), &asked)));
        assert_eq!(both_ways(&twice, &asked).0.answer(), ruling.answer());
    }
}

/// The second stage of the pipe: decides on the number the first one found (it takes only 4).
struct Even<'c>(&'c AtomicUsize);

impl Decide<u8> for Even<'_> {
    type Yes = u8;
    type No = Denied;

    fn decide(&self, n: &u8) -> R {
        self.0.fetch_add(1, Ordering::Relaxed);
        if *n == 4 {
            Ruling::Yes(n + 1)
        } else {
            Ruling::No(OTHER)
        }
    }
}

#[test]
fn then_decides_on_the_result_and_stops_at_anything_else() {
    let asked = AtomicUsize::new(0);
    let pipe = |r| Then(Ready(Says(r, &asked)), Ready(Even(&asked)));
    let run = |r| both_ways(&pipe(r), &asked);
    assert_eq!(run(R::Yes(4)), (Ruling::Yes(5), 2));
    assert_eq!(run(R::Yes(3)), (Ruling::No(Either::Second(OTHER)), 2));
    assert_eq!(run(R::No(NO)), (Ruling::No(Either::First(NO)), 1));
    assert_eq!(run(R::Nothing), (Ruling::Nothing, 1));
    assert_eq!(run(R::NotYet(waits("a"))), (Ruling::NotYet(waits("a")), 1));
}

#[test]
fn either_answers_with_the_reason_that_is_there() {
    let first: Either<Denied, Denied> = Either::First(NO);
    let second: Either<Denied, Denied> = Either::Second(OTHER);
    assert_eq!(first.code(), NO.code());
    assert_eq!(second.code(), OTHER.code());
    assert_eq!(second.kind().key(), "forbidden");
}

#[test]
fn first_says_takes_the_first_that_is_not_silent() {
    let asked = AtomicUsize::new(0);
    for ruling in four() {
        let parts = vec![
            Says(R::Nothing, &asked),
            Says(ruling.clone(), &asked),
            Says(R::Yes(9), &asked),
        ];
        let (got, count) = both_ways(&FirstSays::of(parts).unwrap(), &asked);
        if ruling == Ruling::Nothing {
            assert_eq!((got, count), (Ruling::Yes(9), 3));
        } else {
            assert_eq!((got, count), (ruling, 2));
        }
    }
    let silent = FirstSays::of(vec![Says(R::Nothing, &asked)]).unwrap();
    assert_eq!(both_ways(&silent, &asked).0, Ruling::Nothing);
}

#[test]
fn abstain_has_no_say_and_is_neutral() {
    let asked = AtomicUsize::new(0);
    let abstain = Abstain::<u8, Denied>::default();
    assert_eq!(both_ways(&abstain, &asked).0, Ruling::Nothing);
}

#[test]
fn different_rules_stand_in_one_list_behind_dyn() {
    let asked = AtomicUsize::new(0);
    let sync: Vec<Box<dyn Decide<(), Yes = u8, No = Denied> + '_>> =
        vec![Box::new(Abstain::new()), Box::new(Says(R::Yes(1), &asked))];
    assert_eq!(All::of(sync).unwrap().decide(&()), Ruling::Yes(vec![1]));
    let mixed: Vec<Box<dyn DecideAsync<(), Yes = u8, No = Denied> + '_>> = vec![
        Box::new(Ready(Abstain::new())),
        Box::new(Says(R::Yes(2), &asked)),
    ];
    let all = All::of(mixed).unwrap();
    let mut future = all.decide_async(&());
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    assert_eq!(
        future.as_mut().poll(&mut context),
        std::task::Poll::Ready(Ruling::Yes(vec![2]))
    );
}
