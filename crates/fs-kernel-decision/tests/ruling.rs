//! The four answers: the one way to a result, the projection, the maps and the two-valued source.

mod common;

use common::Denied;
use fs_kernel_decision::{Answer, Needed, Pending, Ruling, Why};

type R = Ruling<u8, Denied>;

fn not_yet() -> R {
    Ruling::NotYet(Pending::missing(Needed::unreadable()))
}

#[test]
fn only_a_yes_grants_and_the_projection_is_kleene() {
    let table: [(R, Option<u8>, Answer); 4] = [
        (Ruling::Yes(7), Some(7), Answer::Yes),
        (Ruling::No(Denied("no-rule")), None, Answer::No),
        (Ruling::Nothing, None, Answer::Open),
        (not_yet(), None, Answer::Open),
    ];
    for (ruling, granted, answer) in table {
        assert_eq!(ruling.answer(), answer);
        assert_eq!(ruling.granted(), granted);
    }
}

#[test]
fn map_yes_turns_the_result_and_nothing_else() {
    let turn = |r: R| r.map_yes(|n| u16::from(n) + 1);
    assert_eq!(turn(Ruling::Yes(7)), Ruling::Yes(8));
    assert_eq!(
        turn(Ruling::No(Denied("no-rule"))),
        Ruling::No(Denied("no-rule"))
    );
    assert_eq!(turn(Ruling::Nothing), Ruling::Nothing);
    assert_eq!(
        turn(not_yet()),
        Ruling::NotYet(Pending::missing(Needed::unreadable()))
    );
}

#[test]
fn map_no_turns_the_reason_and_nothing_else() {
    let turn = |r: R| r.map_no(|_| Denied("other"));
    assert_eq!(turn(Ruling::Yes(7)), Ruling::Yes(7));
    assert_eq!(
        turn(Ruling::No(Denied("no-rule"))),
        Ruling::No(Denied("other"))
    );
    assert_eq!(turn(Ruling::Nothing), Ruling::Nothing);
    assert_eq!(turn(not_yet()), not_yet());
}

#[test]
fn a_two_valued_rule_is_a_ruling() {
    assert_eq!(R::from(Ok(1)), Ruling::Yes(1));
    assert_eq!(
        R::from(Err(Denied("no-rule"))),
        Ruling::No(Denied("no-rule"))
    );
}

#[test]
fn a_reason_answers_with_its_kind_and_code() {
    let why = Denied("no-rule");
    assert_eq!(why.kind().key(), "forbidden");
    assert_eq!(why.kind().status().code(), 403);
    assert_eq!(why.code().to_string(), "no-rule");
}
