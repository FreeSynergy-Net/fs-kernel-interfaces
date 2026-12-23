//! Kit rows of `PersonFactsAnswer`: typed value, wire round trip, the clamp, a bad word is refused.

use fs_kernel_decision::Answer;
use fs_kernel_interfaces::people_capnp::{FactState, person_facts_answer};
use fs_kernel_person_directory::facts_wire::{decode, encode};
use fs_kernel_person_directory::{PersonFactsAnswer, UnknownFactState};

const ALL: [Answer; 3] = [Answer::Yes, Answer::No, Answer::Open];

fn built(
    agent: FactState,
    supervised: FactState,
) -> capnp::message::Builder<capnp::message::HeapAllocator> {
    let mut m = capnp::message::Builder::new_default();
    let mut b = m.init_root::<person_facts_answer::Builder<'_>>();
    b.set_agent(agent);
    b.set_supervised(supervised);
    m
}

#[test]
fn encode_then_decode_is_equal() {
    for a in ALL {
        let facts = PersonFactsAnswer::until_seat_rule(a);
        let mut m = capnp::message::Builder::new_default();
        encode(&facts, m.init_root::<person_facts_answer::Builder<'_>>());
        let r = m
            .get_root_as_reader::<person_facts_answer::Reader<'_>>()
            .expect("root");
        assert_eq!(
            r.get_supervised(),
            Ok(FactState::Open),
            "never a value written"
        );
        assert_eq!(decode(r), Ok(facts));
    }
}

#[test]
fn a_wire_supervised_value_is_read_as_open() {
    // RED PROOF of the clamp: the wire says supervised=yes / no, the value says Open.
    for s in [FactState::Yes, FactState::No] {
        let m = built(FactState::Yes, s);
        let got = decode(m.get_root_as_reader().expect("root")).expect("valid");
        assert_eq!(got.agent(), Answer::Yes);
        assert_eq!(got.supervised(), Answer::Open);
    }
}

#[test]
fn a_word_outside_the_enum_is_refused() {
    // RED PROOF: an unknown word in either field is refused, never read as Open. The words are patched into the
    // flat message (segment table 8 bytes, root pointer 8 bytes, then the data: agent u16, supervised u16).
    for (at, word) in [(16usize, 3u16), (18, u16::MAX)] {
        let m = built(FactState::Open, FactState::Open);
        let mut bytes = capnp::serialize::write_message_to_words(&m);
        bytes[at..at + 2].copy_from_slice(&word.to_le_bytes());
        let read = capnp::serialize::read_message_from_flat_slice(
            &mut bytes.as_slice(),
            capnp::message::ReaderOptions::new(),
        )
        .expect("message");
        let root = read
            .get_root::<person_facts_answer::Reader<'_>>()
            .expect("root");
        assert_eq!(decode(root), Err(UnknownFactState(word)));
    }
}

#[test]
fn the_zero_struct_is_nothing_known() {
    let m = built(FactState::Open, FactState::Open);
    assert_eq!(
        decode(m.get_root_as_reader().expect("root")),
        Ok(PersonFactsAnswer::unknown())
    );
}

#[test]
fn supervised_is_always_unknown_until_the_seat_rule() {
    for a in ALL {
        let facts = PersonFactsAnswer::until_seat_rule(a);
        assert_eq!(facts.agent(), a);
        assert_eq!(facts.supervised(), Answer::Open);
    }
}

mod text {
    use super::*;
    use fs_kernel_person_directory::facts_wire::{FactsTextError, from_text, to_text};

    fn hex_of(bytes: &[u8]) -> String {
        use std::fmt::Write as _;
        bytes.iter().fold(String::new(), |mut h, b| {
            let _ = write!(h, "{b:02x}");
            h
        })
    }

    #[test]
    fn the_text_round_trips() {
        for a in ALL {
            let one = PersonFactsAnswer::until_seat_rule(a);
            let text = to_text(&one);
            assert!(
                text.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            );
            assert_eq!(from_text(&text), Ok(one));
        }
        assert_eq!(
            from_text(&to_text(&PersonFactsAnswer::unknown())),
            Ok(PersonFactsAnswer::unknown())
        );
    }

    #[test]
    fn a_text_supervised_value_is_read_as_open() {
        for s in [FactState::Yes, FactState::No] {
            let m = built(FactState::No, s);
            let hex = hex_of(&capnp::serialize::write_message_to_words(&m));
            let got = from_text(&hex).expect("valid");
            assert_eq!(got.agent(), Answer::No);
            assert_eq!(got.supervised(), Answer::Open);
        }
    }

    #[test]
    fn garbage_is_refused() {
        for bad in [
            "",
            "zz",
            "abc",
            "maybe",
            "agent=no supervised=unknown",
            "é1",
            "0g",
        ] {
            assert!(from_text(bad).is_err(), "{bad:?}");
        }
        assert_eq!(from_text("abc"), Err(FactsTextError::NotHex));
        assert_eq!(from_text("zz"), Err(FactsTextError::NotHex));
        // valid hex, no message
        assert_eq!(from_text("00"), Err(FactsTextError::NotMessage));
        assert_eq!(from_text(""), Err(FactsTextError::NotMessage));
    }

    #[test]
    fn a_plus_sign_in_a_hex_position_is_refused() {
        let good = to_text(&PersonFactsAnswer::unknown());
        // same length, first pair replaced by "+1" (from_str_radix alone would take it as 1)
        let bad = format!("+1{}", &good[2..]);
        assert_eq!(from_text(&bad), Err(FactsTextError::NotHex));
        assert_eq!(from_text("+1"), Err(FactsTextError::NotHex));
    }

    #[test]
    fn bytes_after_the_message_are_refused() {
        let good = to_text(&PersonFactsAnswer::unknown());
        assert_eq!(from_text(&good), Ok(PersonFactsAnswer::unknown()));
        for extra in ["00", "0000000000000000"] {
            assert_eq!(
                from_text(&format!("{good}{extra}")),
                Err(FactsTextError::TrailingBytes)
            );
        }
    }

    #[test]
    fn a_word_outside_the_enum_in_the_text_is_refused() {
        for (at, word) in [(16usize, 3u16), (18, u16::MAX)] {
            let m = built(FactState::Open, FactState::Open);
            let mut bytes = capnp::serialize::write_message_to_words(&m);
            bytes[at..at + 2].copy_from_slice(&word.to_le_bytes());
            let hex = hex_of(&bytes);
            assert_eq!(
                from_text(&hex),
                Err(FactsTextError::Unknown(UnknownFactState(word)))
            );
        }
    }
}
