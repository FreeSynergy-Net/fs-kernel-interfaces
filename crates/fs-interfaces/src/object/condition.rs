//! "Is this fulfilled?" - one trait for every condition, with three answers.
//!
//! Pattern: Specification as a Composite (Interpreter) - leaves (work complete, vote passed, consensus, lot drawn; they live in their
//! modules, e.g. `fs-tally`) and the combinators [`All`] (AND), [`Any`] (OR), [`One`] (XOR), [`Not`] are objects of the SAME trait.
//! Deviation: three-valued (Kleene): [`Answer::Open`] = not decided yet. A leaf that cannot read its facts answers `Open`, never `Yes`.
//! `One` is "exactly one" (for two parts that is XOR); parity over more parts would be a different object.

use std::future::Future;
use std::pin::Pin;

use fs_types::Utc;

use crate::module::{Refusal, Value};

use super::{Dispatch, Keyed, Registry};

/// The three answers. The logic over them stands ONLY here (`and`, `or`, `not`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Fulfilled.
    Yes,
    /// Not fulfilled.
    No,
    /// Not decided yet.
    Open,
}

impl Answer {
    /// Kleene AND.
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::No, _) | (_, Self::No) => Self::No,
            (Self::Yes, Self::Yes) => Self::Yes,
            _ => Self::Open,
        }
    }

    /// Kleene OR.
    #[must_use]
    pub fn or(self, other: Self) -> Self {
        self.not().and(other.not()).not()
    }

    /// Kleene NOT: `Open` stays `Open`.
    #[must_use]
    #[allow(clippy::should_implement_trait)] // three-valued: `std::ops::Not` would suggest a boolean
    pub fn not(self) -> Self {
        match self {
            Self::Yes => Self::No,
            Self::No => Self::Yes,
            Self::Open => Self::Open,
        }
    }
}

/// The answer of a condition: a boxed local future, like [`Reply`](super::Reply) but never an error.
pub type Verdict<'a> = Pin<Box<dyn Future<Output = Answer> + 'a>>;

/// Pattern: Specification - is this fulfilled at `at`? A leaf reads what it needs through `bus` (the same in both link modes).
pub trait Condition {
    /// The answer. Never an error: what cannot be known is [`Answer::Open`].
    fn fulfilled<'a>(&'a self, bus: &'a dyn Dispatch, at: Utc) -> Verdict<'a>;
}

/// AND: every part. With no part it is `Yes` (as in logic); a maker therefore REFUSES a description without parts, so an empty
/// list can never open a gate by accident.
pub struct All(pub Vec<Box<dyn Condition>>);

/// OR: at least one part. With no part it is `No`.
pub struct Any(pub Vec<Box<dyn Condition>>);

/// XOR: exactly one part. Two `Yes` are `No` even while other parts are still open. With no part it is `No`.
pub struct One(pub Vec<Box<dyn Condition>>);

/// NOT.
pub struct Not(pub Box<dyn Condition>);

/// Join the answers of `parts` with `join`, starting at `start`; stop asking once the answer is `settled` (it cannot change any more).
async fn fold(
    parts: &[Box<dyn Condition>],
    bus: &dyn Dispatch,
    at: Utc,
    start: Answer,
    settled: Answer,
    join: fn(Answer, Answer) -> Answer,
) -> Answer {
    let mut so_far = start;
    for part in parts {
        if so_far == settled {
            break;
        }
        so_far = join(so_far, part.fulfilled(bus, at).await);
    }
    so_far
}

impl Condition for All {
    fn fulfilled<'a>(&'a self, bus: &'a dyn Dispatch, at: Utc) -> Verdict<'a> {
        Box::pin(fold(&self.0, bus, at, Answer::Yes, Answer::No, Answer::and))
    }
}

impl Condition for Any {
    fn fulfilled<'a>(&'a self, bus: &'a dyn Dispatch, at: Utc) -> Verdict<'a> {
        Box::pin(fold(&self.0, bus, at, Answer::No, Answer::Yes, Answer::or))
    }
}

impl Condition for One {
    fn fulfilled<'a>(&'a self, bus: &'a dyn Dispatch, at: Utc) -> Verdict<'a> {
        Box::pin(async move {
            let (mut yes, mut open) = (0_usize, false);
            for part in &self.0 {
                match part.fulfilled(bus, at).await {
                    Answer::Yes if yes == 1 => return Answer::No,
                    Answer::Yes => yes = 1,
                    Answer::Open => open = true,
                    Answer::No => {}
                }
            }
            match (open, yes) {
                (true, _) => Answer::Open,
                (false, 1) => Answer::Yes,
                (false, _) => Answer::No,
            }
        })
    }
}

impl Condition for Not {
    fn fulfilled<'a>(&'a self, bus: &'a dyn Dispatch, at: Utc) -> Verdict<'a> {
        Box::pin(async move { self.0.fulfilled(bus, at).await.not() })
    }
}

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

/// Pattern: Factory Method in a Registry - builds the condition object of ONE kind from its description. A module adds its leaves by
/// registering makers; the combinators are makers like any other.
pub trait ConditionMaker: Keyed {
    /// The object for `spec`; `makers` builds the parts.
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
