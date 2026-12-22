//! `All` and `Any`: the two lists, asked as `Decide` and as `DecideAsync`.

mod common;
#[path = "common/rules.rs"]
mod rules;

use std::sync::atomic::AtomicUsize;

use common::Denied;
use fs_kernel_decision::{All, Any, FirstSays, Ruling, Why};
use fs_kernel_types::TypeProblem;
use rules::{R, Says, both_ways, four};

const NO: Denied = Denied("no-rule");
const OTHER: Denied = Denied("other");

#[test]
fn all_and_any_answer_every_pair_and_stop_early() {
    let asked = AtomicUsize::new(0);
    for left in four() {
        for right in four() {
            let parts = || vec![Says(left.clone(), &asked), Says(right.clone(), &asked)];
            let silent = left == Ruling::Nothing || right == Ruling::Nothing;
            let says_no = |r: &R| matches!(r, Ruling::No(_));
            let says_yes = |r: &R| matches!(r, Ruling::Yes(_));
            let waiting = |r: &R| matches!(r, Ruling::NotYet(_));

            let (got, count) = both_ways(&All::of(parts()).unwrap(), &asked);
            assert_eq!(got.answer(), left.answer().and(right.answer()));
            assert_eq!(
                got == Ruling::Nothing,
                silent && !says_no(&left) && !says_no(&right)
            );
            assert_eq!(count, if says_no(&left) { 1 } else { 2 });

            let (got, count) = both_ways(&Any::of(parts()).unwrap(), &asked);
            assert_eq!(got.answer(), left.answer().or(right.answer()));
            assert_eq!(
                got == Ruling::Nothing,
                silent
                    && !says_yes(&left)
                    && !says_yes(&right)
                    && !waiting(&left)
                    && !waiting(&right)
            );
            assert_eq!(count, if says_yes(&left) { 1 } else { 2 });
        }
    }
}

#[test]
fn a_list_of_one_answers_as_its_part() {
    let asked = AtomicUsize::new(0);
    for ruling in four() {
        let one = || vec![Says(ruling.clone(), &asked)];
        let (got, _) = both_ways(&All::of(one()).unwrap(), &asked);
        assert_eq!(got, ruling.clone().map_yes(|y| vec![y]));
        let (got, _) = both_ways(&Any::of(one()).unwrap(), &asked);
        assert_eq!(got.answer(), ruling.answer());
        assert_eq!(got == Ruling::Nothing, ruling == Ruling::Nothing);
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
