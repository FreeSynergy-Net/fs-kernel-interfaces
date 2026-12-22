//! The answer to a request: a ruling, not a type of its own.
//!
//! Pattern: Result Object (the standard's own [`Ruling`]) - the answer to "may I do this?" IS a ruling, so every
//! combinator of the standard works on it; this file only names the shape and the two small objects it carries.
//!
//! Yes is [`Accepted`], no is a [`Refusal`], asking first is `NotYet(Pending::missing(Needed "confirm"))` ([`ask`]). The
//! crate ships exactly two words the standard itself needs: the code [`NO_SAY`] and the need key [`CONFIRM`]. Every other
//! code is data, owned by whoever refuses, with its sentences in text objects.
//!
//! One rule for "nobody owns it": `Ruling::Nothing` is SHOWN as a refusal with the code [`NO_SAY`] (an adapter turns the
//! one into the other; there is no third way). The sentence of a refusal is trimmed: a blank text shows its code. Note for the
//! kit row `request.said-never-empty`: the object itself guarantees a non-empty sentence, so the row can go red only through
//! a fixture without samples (`NoSamples`).

use fs_kernel_registry::Keyed;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{BasicValue, Surroundings, Text, TextObject, Variants};

use crate::{NeedKey, Needed, Pending, ProblemKind, ReasonCode, Ruling, Status, Why};

/// The code of "nobody owns the target": the Null Object answer of a request.
pub const NO_SAY: ReasonCode = ReasonCode::fixed("no-say");

/// The need key of "ask first": the request comes again with the confirmation set.
pub const CONFIRM: NeedKey = NeedKey::fixed("confirm");

/// Pattern: Result Object - the answer to a request: [`Accepted`], a [`Refusal`], or not yet (ask first, see [`ask`]).
/// A NAME for the shape, not a new enum.
pub type RequestAnswer = Ruling<Accepted, Refusal>;

/// Pattern: Value Object - done; the next read shows it.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Accepted;

impl Accepted {
    /// The one value.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

/// Pattern: Strategy - the kind of problem of a refused request (`declined`, 403).
#[derive(Clone, Copy, Debug)]
pub struct Declined;

impl Keyed for Declined {
    fn key(&self) -> &'static str {
        "declined"
    }
}

impl ProblemKind for Declined {
    fn status(&self) -> Status {
        const FORBIDDEN: Status = Status::fixed(403);
        FORBIDDEN
    }
}

/// Pattern: Value Object - why a request was refused: a code (data of the refuser) and the sentence for the reader as a
/// text object (all languages). A reason never vanishes into an empty line: with no text it says its code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    code: ReasonCode,
    said: TextObject<Text>,
}

impl Refusal {
    /// A refusal with this code and this sentence.
    #[must_use]
    pub fn new(code: ReasonCode, said: TextObject<Text>) -> Self {
        Self { code, said }
    }

    /// The code.
    #[must_use]
    pub fn code(&self) -> &ReasonCode {
        &self.code
    }

    /// What to tell the reader: the sentence in their language; when there is none (empty text object), the code.
    #[must_use]
    pub fn said(&self, around: &Surroundings) -> String {
        self.said
            .show(around)
            .into_value()
            .map(BasicValue::canonical)
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| self.code.as_str().to_owned())
    }
}

impl Why for Refusal {
    fn kind(&self) -> &'static dyn ProblemKind {
        &Declined
    }

    fn code(&self) -> ReasonCode {
        self.code.clone()
    }
}

/// Ask first: the request is not answered until it comes again with the confirmation set. `question` is the sentence
/// for the reader, if there is one.
pub fn ask(question: Option<TextObject<Text>>) -> RequestAnswer {
    let need = Needed::of(CONFIRM);
    Ruling::NotYet(Pending::missing(match question {
        Some(said) => need.with_said(said),
        None => need,
    }))
}

/// Whether `answer` asks for a confirmation.
#[must_use]
pub fn asks_confirm(answer: &RequestAnswer) -> bool {
    match answer {
        Ruling::NotYet(pending) => pending
            .wake()
            .1
            .iter()
            .any(|need| need.key() == Some(&CONFIRM)),
        _ => false,
    }
}
