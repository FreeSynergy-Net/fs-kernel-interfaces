//! `Ruling::and`, `or` and `not` over the 4x4 table of rulings.

mod common;
#[allow(dead_code)] // the counting rules are for the combinators
#[path = "common/rules.rs"]
mod rules;

use common::Denied;
use fs_kernel_decision::Ruling;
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
        [Ruling::Yes(11), n(), Ruling::Yes(1), w()],
        [n(), n(), n(), n()],
        [Ruling::Yes(1), n(), o(), w()],
        [w(), n(), w(), w()],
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
        [y(), n(), n(), w()],
        [y(), n(), o(), w()],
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

/// Where both sides have a say the projection is the Kleene logic of conditions; a nothing is neutral instead.
#[test]
fn the_projection_agrees_with_kleene_where_both_have_a_say() {
    for left in four() {
        for right in four() {
            let silent = left == Ruling::Nothing || right == Ruling::Nothing;
            if !silent {
                assert_eq!(
                    left.clone().and(right.clone(), |a, _| a).answer(),
                    left.answer().and(right.answer())
                );
                assert_eq!(
                    left.clone().or(right.clone(), |a, _| a).answer(),
                    left.answer().or(right.answer())
                );
            }
        }
        assert_eq!(left.clone().not().answer(), left.answer().not());
        assert_eq!(left.clone().not().not().answer(), left.answer());
    }
}
