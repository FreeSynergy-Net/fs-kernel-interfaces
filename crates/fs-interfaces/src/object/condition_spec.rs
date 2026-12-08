//! A condition as data, and the makers that build the objects from it.
//!
//! Pattern: Factory Method in a Registry - workflows and effects are descriptions, not programs: a [`ConditionSpec`] names a kind,
//! its arguments and its parts; the [`ConditionMaker`] of that kind builds the object. Deviation: none.

use crate::module::{Refusal, Value};

use super::{Condition, Keyed, Registry};

/// Pattern: Value Object - a condition as data (workflows and effects are descriptions, not programs): a kind, its arguments, its parts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConditionSpec {
    /// The key of the maker (`all`, `any`, `one`, `not`, `tally.passed`, `work.complete` ...).
    pub kind: String,
    /// Arguments of a leaf, by name.
    pub args: Vec<Value>,
    /// The parts of a combinator.
    pub parts: Vec<ConditionSpec>,
}

/// The prefix of the argument names that say what a condition is asked ABOUT (`about.run`, `about.sender`, `about.giver`,
/// `about.result`). A stored description never carries one: they are added by [`ConditionSpec::about`] when it is asked.
pub const ABOUT: &str = "about.";
/// The fact every leaf reads that asks about ONE object: its id (the same word as the record of a command).
/// Without it such a leaf answers `Open`.
pub const ABOUT_RECORD: &str = "about.record";
/// The kind of the object [`ABOUT_RECORD`] names (`Task`); a leaf of another kind answers `No`.
pub const ABOUT_KIND: &str = "about.kind";

impl ConditionSpec {
    /// Whether an argument anywhere in this description (its own or one of a part) already says what it is asked about.
    /// A [`ProfileSubject`](super::ProfileSubject) refuses such a profile in `check`.
    #[must_use]
    pub fn is_bound(&self) -> bool {
        self.args.iter().any(|a| a.path.starts_with(ABOUT)) || self.parts.iter().any(Self::is_bound)
    }

    /// The same description, asked about `facts`: every LEAF (a description without parts) gets them as arguments, a
    /// combinator hands them down. A stored condition is a template (`giver.in_group(ours)`, `run.sealed`); this is the ONE
    /// way it learns which giver, result or run is meant - no module has a placeholder scheme of its own.
    /// The maker of a leaf reads the facts it needs like any other argument and answers `Open` when one is missing.
    /// EVERY description that comes from a store goes through here before [`ConditionMaker::make`], also with no facts
    /// (`about(&[])`): this call is what refuses a stored description that says what it is about.
    ///
    /// # Errors
    /// `bad-arguments`: a fact whose name does not start with [`ABOUT`], an empty fact name after the prefix, the same fact
    /// twice, or a description that is bound already - what is stored never fixes what it is asked about, so a profile
    /// cannot answer about somebody else than the one in question.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn about(&self, facts: &[Value]) -> Result<Self, Refusal> {
        let named = |f: &Value| f.path.len() > ABOUT.len() && f.path.starts_with(ABOUT);
        let twice = |(i, f): (usize, &Value)| facts[..i].iter().any(|g| g.path == f.path);
        if !facts.iter().all(named) || facts.iter().enumerate().any(twice) {
            return Err(Refusal::of(
                "bad-arguments",
                400,
                "a fact is named about.<what>, once",
            ));
        }
        if self.is_bound() {
            return Err(Refusal::of(
                "bad-arguments",
                400,
                "a stored condition never says what it is asked about",
            ));
        }
        Ok(self.bound(facts))
    }

    fn bound(&self, facts: &[Value]) -> Self {
        let mut out = self.clone();
        if out.parts.is_empty() {
            out.args.extend(facts.iter().cloned());
        } else {
            out.parts = self.parts.iter().map(|p| p.bound(facts)).collect();
        }
        out
    }
}

/// Pattern: Factory Method in a Registry - builds the condition object of ONE kind from its description. A module adds its leaves by
/// registering makers; the combinators are makers like any other.
///
/// `Send + Sync`: a maker is pure by its contract and holds no connection, so one registry may serve every thread.
pub trait ConditionMaker: Keyed + Send + Sync {
    /// The object for `spec`; `makers` builds the parts.
    ///
    /// `make` cannot tell a description that was asked about something from a stored one that carries an `about.`
    /// argument. So the rule of the contract is on the caller: a description that comes from a store goes through
    /// [`ConditionSpec::about`] BEFORE `make`, also when there is nothing to say (`about(&[])`). A maker reads who or
    /// what it is about only from the `about.` arguments and refuses an argument name it does not know.
    ///
    /// # Errors
    /// `bad-arguments`: the description does not fit this kind; `unknown-kind`: a part names a kind nobody registered.
    #[allow(clippy::result_large_err)]
    fn make(
        &self,
        spec: &ConditionSpec,
        makers: &Registry<dyn ConditionMaker>,
    ) -> Result<Box<dyn Condition>, Refusal>;
}
