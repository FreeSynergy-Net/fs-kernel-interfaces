//! A condition as data, and the makers that build the objects from it.
//!
//! Pattern: Factory Method in a Registry - workflows and effects are descriptions, not programs: a [`ConditionSpec`] names a kind,
//! its arguments and its parts; the [`ConditionMaker`] of that kind builds the object from the [`Bound`] form of it.
//! Deviation: none.
//!
//! Pattern: Typestate - a [`ConditionSpec`] (stored) becomes a [`Bound`] (asked about something, possibly nothing) only
//! through [`ConditionSpec::about`], and a maker takes only the second. Both stand in this file, so that nothing else
//! can build a [`Bound`].

use crate::module::kinds;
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

/// The prefix of the names of the facts that say what a condition is asked ABOUT (`about.run`, `about.sender`,
/// `about.giver`, `about.result`). A stored description never carries one: they are given to [`ConditionSpec::about`] when
/// it is asked, and stand in [`Bound::facts`], never among the arguments.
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

    /// This description, asked about `facts`: every LEAF (a description without parts) gets them as [`Bound::facts`], a
    /// combinator hands them down. A stored condition is a template (`giver.in_group(ours)`, `run.sealed`); this is the ONE
    /// way it learns which giver, result or run is meant - no module has a placeholder scheme of its own.
    /// It is also the one way to a [`Bound`], and so to [`ConditionMaker::make`]: every description goes through here,
    /// also with nothing to say (`about(&[])`) - this call is what refuses one that says itself what it is about.
    ///
    /// # Errors
    /// `bad-arguments`: a fact whose name does not start with [`ABOUT`], an empty fact name after the prefix, the same fact
    /// twice, or a description with an `about.` argument of its own - what is stored never fixes what it is asked about, so
    /// a profile cannot answer about somebody else than the one in question.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn about(&self, facts: &[Value]) -> Result<Bound, Refusal> {
        let named = |f: &Value| f.path.len() > ABOUT.len() && f.path.starts_with(ABOUT);
        let twice = |(i, f): (usize, &Value)| facts[..i].iter().any(|g| g.path == f.path);
        if !facts.iter().all(named) || facts.iter().enumerate().any(twice) {
            return Err(Refusal::saying(
                &kinds::BAD_ARGUMENTS,
                "a fact is named about.<what>, once",
            ));
        }
        if self.is_bound() {
            return Err(Refusal::saying(
                &kinds::BAD_ARGUMENTS,
                "a stored condition never says what it is asked about",
            ));
        }
        Ok(self.bind(facts))
    }

    fn bind(&self, facts: &[Value]) -> Bound {
        Bound {
            kind: self.kind.clone(),
            args: self.args.clone(),
            facts: if self.parts.is_empty() {
                facts.to_vec()
            } else {
                Vec::new()
            },
            parts: self.parts.iter().map(|p| p.bind(facts)).collect(),
        }
    }
}

/// Pattern: Typestate - a description that was asked about something: what was STORED ([`Bound::kind`], [`Bound::args`],
/// [`Bound::parts`]) and, apart from it, what it is asked about ([`Bound::facts`]). Only [`ConditionSpec::about`] makes
/// one, so a stored description that was never asked cannot reach a maker.
///
/// ```compile_fail
/// let unasked = fs_kernel_interfaces::object::Bound::default();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    kind: String,
    args: Vec<Value>,
    facts: Vec<Value>,
    parts: Vec<Bound>,
}

impl Bound {
    /// The key of the maker.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The stored arguments; never one whose name starts with [`ABOUT`].
    #[must_use]
    pub fn args(&self) -> &[Value] {
        &self.args
    }

    /// What this leaf is asked about, by the full name (`about.record`), each once. Empty on a description with parts.
    #[must_use]
    pub fn facts(&self) -> &[Value] {
        &self.facts
    }

    /// The text of the fact `name` (the full name, [`ABOUT_RECORD`]); `None` when it was not said.
    #[must_use]
    pub fn fact(&self, name: &str) -> Option<&str> {
        self.facts
            .iter()
            .find(|f| f.path == name)
            .map(|f| f.text.as_str())
    }

    /// The parts, asked about the same facts: a combinator hands each to the maker of its kind.
    #[must_use]
    pub fn parts(&self) -> &[Bound] {
        &self.parts
    }
}

/// Pattern: Registry - the lookup a maker asks for the maker of a part. Deviation: only the reading side, as an
/// interface, so that a caller can lay several together for ONE build (its own combinators over the leaves of a
/// module's registry) without a maker holding any of it.
///
/// `None` is final: the caller of `get` refuses the whole description (`bad-arguments`, `unknown-part`), it never skips a part. No
/// `Send`/`Sync` bound: a lookup may live on the stack of one build and borrow what it needs.
pub trait Makers {
    /// The maker of `kind`; `None` when nobody answers for it.
    fn get(&self, kind: &str) -> Option<&dyn ConditionMaker>;
}

impl Makers for Registry<dyn ConditionMaker> {
    fn get(&self, kind: &str) -> Option<&dyn ConditionMaker> {
        Registry::get(self, kind)
    }
}

/// Pattern: Factory Method in a Registry - builds the condition object of ONE kind from its description. A module adds its leaves by
/// registering makers; the combinators are makers like any other.
///
/// `Send + Sync`: a maker is pure by its contract and holds no connection, so one registry may serve every thread.
pub trait ConditionMaker: Keyed + Send + Sync {
    /// The object for `bound`; `makers` builds the parts. A combinator asks THIS lookup for each part and hands it on,
    /// never a registry it holds or lives in.
    ///
    /// A maker reads who or what it is about only from [`Bound::facts`] and answers `Open` when one it needs is missing;
    /// a fact it does not need is no fault. It refuses an argument name ([`Bound::args`]) it does not know.
    ///
    /// # Errors
    /// `bad-arguments`: the description does not fit this kind; with the detail `unknown-part`: a part names a kind nobody registered.
    #[allow(clippy::result_large_err)]
    fn make(&self, bound: &Bound, makers: &dyn Makers) -> Result<Box<dyn Condition>, Refusal>;
}
