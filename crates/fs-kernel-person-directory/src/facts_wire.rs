//! The wire form of [`PersonFactsAnswer`]: the ONE adapter between the value and the generated schema struct.
//!
//! Pattern: Adapter – maps the typed value to the capnp builder/reader of `people.capnp` and back; the
//! `FactState` <-> `Answer` mapping stands only here (no hand-copied ordinals, the generated enum is matched by name).
//!
//! [`to_text`] / [`from_text`] are the TEXT carrier of the same message (lowercase hex of ONE capnp message), for a slot
//! that has no typed answer yet (`WriteResult.text`, a record value). Hosted once here; modules never copy it.

use std::fmt::Write as _;

use crate::facts::{PersonFactsAnswer, UnknownFactState};
use fs_kernel_decision::Answer;
use fs_kernel_interfaces::people_capnp::{FactState, person_facts_answer};

/// Write the value into the schema struct. `supervised` is ALWAYS written as `open`: the seat rule is not in force
/// (CHECKLIST C-1/C-2b), so no value of the type can carry another one; this is the writer's own floor as well.
pub fn encode(facts: &PersonFactsAnswer, mut out: person_facts_answer::Builder<'_>) {
    out.set_agent(state(facts.agent()));
    out.set_supervised(state(Answer::Open));
}

/// Read the schema struct once at the outer edge. `supervised` is read as `Open` whatever valid word arrives: the
/// value is built through [`PersonFactsAnswer::until_seat_rule`], the one clamp.
///
/// # Errors
/// [`UnknownFactState`] for a word that is no `FactState` of this version in either field (fails closed, never
/// `Open` by guess).
pub fn decode(
    input: person_facts_answer::Reader<'_>,
) -> Result<PersonFactsAnswer, UnknownFactState> {
    let supervised = input.get_supervised();
    let agent = input.get_agent();
    // Both fields are checked, so a bad `supervised` word is refused although its value is not used.
    let agent = answer(agent.map_err(|e| UnknownFactState(e.0))?);
    supervised.map_err(|e| UnknownFactState(e.0))?;
    Ok(PersonFactsAnswer::until_seat_rule(agent))
}

fn state(a: Answer) -> FactState {
    match a {
        Answer::Open => FactState::Open,
        Answer::Yes => FactState::Yes,
        Answer::No => FactState::No,
    }
}

fn answer(s: FactState) -> Answer {
    match s {
        FactState::Open => Answer::Open,
        FactState::Yes => Answer::Yes,
        FactState::No => Answer::No,
    }
}

/// Why a text is no `person.facts` carrier. Every case fails closed: never an answer by guess.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FactsTextError {
    /// Odd length, a character outside `0-9a-f`/`A-F`, or not ASCII: not hex at all.
    NotHex,
    /// Valid hex, but not one capnp message with a `PersonFactsAnswer` root.
    NotMessage,
    /// One facts message, then more bytes: refused (a carrier holds exactly one message).
    TrailingBytes,
    /// A message, but a word outside `FactState` (see [`UnknownFactState`]).
    Unknown(UnknownFactState),
}

impl std::fmt::Display for FactsTextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotHex => f.write_str("person.facts: text is not hex"),
            Self::NotMessage => f.write_str("person.facts: text is not a facts message"),
            Self::TrailingBytes => f.write_str("person.facts: bytes after the facts message"),
            Self::Unknown(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for FactsTextError {}

/// The value as the text a command answer or a record value carries: lowercase hex of ONE capnp message. The clamp of
/// [`encode`] holds (`supervised` is written `open`).
#[must_use]
pub fn to_text(facts: &PersonFactsAnswer) -> String {
    let mut message = capnp::message::Builder::new_default();
    encode(
        facts,
        message.init_root::<person_facts_answer::Builder<'_>>(),
    );
    let bytes = capnp::serialize::write_message_to_words(&message);
    bytes.iter().fold(String::new(), |mut hex, b| {
        // writing into a String cannot fail
        let _ = write!(hex, "{b:02x}");
        hex
    })
}

/// Read a text made by [`to_text`] once at the outer edge; the clamp of [`decode`] holds.
///
/// # Errors
/// [`FactsTextError`] for anything else (fails closed, never an answer by guess).
pub fn from_text(text: &str) -> Result<PersonFactsAnswer, FactsTextError> {
    // Every char is checked first: `u8::from_str_radix` would accept a leading `+`.
    if !text.len().is_multiple_of(2) || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(FactsTextError::NotHex);
    }
    let bytes = (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16))
        .collect::<Result<Vec<u8>, _>>()
        .map_err(|_| FactsTextError::NotHex)?;
    let mut rest = bytes.as_slice();
    let message = capnp::serialize::read_message_from_flat_slice(
        &mut rest,
        capnp::message::ReaderOptions::new(),
    )
    .map_err(|_| FactsTextError::NotMessage)?;
    if !rest.is_empty() {
        return Err(FactsTextError::TrailingBytes);
    }
    let root = message
        .get_root::<person_facts_answer::Reader<'_>>()
        .map_err(|_| FactsTextError::NotMessage)?;
    decode(root).map_err(FactsTextError::Unknown)
}
