//! Kit rows of `PersonFactsAnswer`: typed round trip, unknown stays Open, a bad word is refused.

use fs_kernel_decision::Answer;
use fs_person_directory::{PersonFactsAnswer, UnknownTri};

const ALL: [Answer; 3] = [Answer::Yes, Answer::No, Answer::Open];

#[test]
fn every_pair_round_trips_through_the_wire_words() {
    for a in ALL {
        for s in ALL {
            let facts = PersonFactsAnswer::new(a, s);
            let (wa, ws) = facts.to_wire();
            assert_eq!(PersonFactsAnswer::from_wire(wa, ws), Ok(facts));
        }
    }
}

#[test]
fn unknown_stays_open_and_is_never_guessed() {
    let none = PersonFactsAnswer::unknown();
    assert_eq!(none.agent(), Answer::Open);
    assert_eq!(none.supervised(), Answer::Open);
    assert_eq!(none.to_wire(), (2, 2));
}

#[test]
fn supervised_is_always_unknown_until_the_seat_rule() {
    for a in ALL {
        let facts = PersonFactsAnswer::until_seat_rule(a);
        assert_eq!(facts.agent(), a);
        assert_eq!(facts.supervised(), Answer::Open);
    }
}

#[test]
fn a_word_outside_the_enum_is_refused() {
    assert_eq!(PersonFactsAnswer::from_wire(3, 0), Err(UnknownTri(3)));
    assert_eq!(
        PersonFactsAnswer::from_wire(0, u16::MAX),
        Err(UnknownTri(u16::MAX))
    );
}
