//! The wire form of [`PersonFactsAnswer`]: the ONE adapter between the value and the generated schema struct.
//!
//! Pattern: Adapter – maps the typed value to the capnp builder/reader of `people.capnp` and back; the
//! `FactState` <-> `Answer` mapping stands only here (no hand-copied ordinals, the generated enum is matched by name).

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
