//! `Ruling::and`, `or`, `not` and `and_keeping` over the 4x4 table of rulings.

mod common;
#[allow(dead_code)] // the counting rules are for the combinators
#[path = "common/rules.rs"]
mod rules;

use common::Denied;
use fs_kernel_decision::{Reasons, Ruling};
use rules::{R, four, waits};

const NO: Denied = Denied("no-rule");
const OTHER: Denied = Denied("other");

#[test]
fn and_over_the_table() {
    let join = |a, b| a * 10 + b;
    let (n, o, w) = (
        || Ruling::No(NO),
        || Ruling::Nothing,
        || Ruling::NotYet(waits("a")),
    );
    let table: [[R; 4]; 4] = [
        [Ruling::Yes(11), n(), o(), w()],
        [n(), n(), n(), n()],
        [o(), n(), o(), o()],
        [w(), n(), o(), w()],
    ];
    for (i, left) in four().into_iter().enumerate() {
        for (j, right) in four().into_iter().enumerate() {
            assert_eq!(left.clone().and(right, join), table[i][j], "{i} {j}");
        }
    }
}

#[test]
fn or_over_the_table() {
    let (y, n, o, w) = (
        || Ruling::Yes(1),
        || Ruling::No(NO),
        || Ruling::Nothing,
        || Ruling::NotYet(waits("a")),
    );
    let table: [[R; 4]; 4] = [
        [y(), y(), y(), y()],
        [y(), n(), o(), w()],
        [y(), o(), o(), w()],
        [y(), w(), w(), w()],
    ];
    for (i, left) in four().into_iter().enumerate() {
        for (j, right) in four().into_iter().enumerate() {
            assert_eq!(left.clone().or(right, |a, _| a), table[i][j], "{i} {j}");
        }
    }
}

#[test]
fn the_left_side_wins_a_tie_and_two_waits_are_merged() {
    let (a, b) = (R::No(NO), R::No(OTHER));
    assert_eq!(a.clone().and(b.clone(), |x, _| x), R::No(NO));
    assert_eq!(a.or(b, |_, y| y), R::No(OTHER));
    assert_eq!(R::Yes(1).or(R::Yes(2), |x, _| x), R::Yes(1));
    let (a, b) = (R::NotYet(waits("a")), R::NotYet(waits("b")));
    let merged = R::NotYet(waits("a").and(waits("b")));
    assert_eq!(a.clone().and(b.clone(), |x, _| x), merged);
    assert_eq!(a.or(b, |x, _| x), merged);
}

/// The projection is the Kleene logic of conditions, on all sixteen pairs.
#[test]
fn the_projection_agrees_with_kleene_on_every_pair() {
    for left in four() {
        for right in four() {
            assert_eq!(
                left.clone().and(right.clone(), |a, _| a).answer(),
                left.answer().and(right.answer())
            );
            assert_eq!(
                left.clone().or(right.clone(), |a, _| a).answer(),
                left.answer().or(right.answer())
            );
        }
        assert_eq!(left.clone().not().answer(), left.answer().not());
        assert_eq!(left.clone().not().not().answer(), left.answer());
    }
}

#[test]
fn and_keeping_joins_two_no_in_order_and_is_and_for_every_other_pair() {
    let join = |a, b| a * 10 + b;
    for left in four() {
        for right in four() {
            let (l, r) = (
                left.clone().map_no(Reasons::one),
                right.clone().map_no(Reasons::one),
            );
            let both_no = matches!((&left, &right), (Ruling::No(_), Ruling::No(_)));
            if !both_no {
                assert_eq!(l.clone().and_keeping(r.clone(), join), l.and(r, join));
            }
        }
    }
    let two = |a, b| Reasons::one(Denied(a)).join(Reasons::one(Denied(b)));
    let left: Ruling<u8, _> = Ruling::No(two("a", "b"));
    let Ruling::No(kept) = left.and_keeping(Ruling::No(two("c", "d")), join) else {
        panic!("two no stay a no");
    };
    let codes: Vec<&str> = kept.iter().map(|reason| reason.0).collect();
    assert_eq!(codes, ["a", "b", "c", "d"]);
}
