//! The rules of a data kind: what may be asked and what the answer is.
//!
//! Pattern: Strategy - the rules of a data kind are exchangeable (ADR 0097 E4), the flow in the wrapper stays the same.

use fs_kernel_decision::{Decide, Ruling};
use fs_kernel_types::Utc;

use super::{Allowed, Context, Denied};

/// Pattern: Parameter Object - what is asked of the rules.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Ask<'a> {
    /// Who asks.
    pub who: &'a Context,
    /// The key of the contract (`card.move`), never the host id.
    pub command: &'a str,
    /// The record it is about, if any.
    pub record: Option<&'a str>,
    /// The time for which is asked: "now" (the clock of the module) at a living call, the event's own time at an imported
    /// event. Rules ask "was a member AT `at`", never "is a member now" (user 66/67).
    pub at: Utc,
}

impl<'a> Ask<'a> {
    /// A question for `command` on `record` at `at`.
    #[must_use]
    pub fn new(who: &'a Context, command: &'a str, record: Option<&'a str>, at: Utc) -> Self {
        Self {
            who,
            command,
            record,
            at,
        }
    }
}

/// Pattern: Specification - the rules of ONE data kind are a [`Decide`] over [`Ask`]; the module writes them, the wrapper asks them
/// before every change and passes only [`Ruling::granted`].
/// Deviation: assumes no living caller (`Ask.at`, open `Caller`); there is no method "who is logged in now".
///
/// `decide` answers from `ask.who.person()` (and `actor()`/`caller()`) and `ask.at` only. It NEVER reads `ask.who.claimed()`: what
/// a program says about itself is history, not a right. Fail-closed: only a yes lets the call pass; a no, a nothing and a
/// not-yet all stop it (the door maps them, one place).
pub trait RightsRules: for<'a> Decide<Ask<'a>, Yes = Allowed, No = Denied> {
    /// Is the field `field` of `record` hidden from `who`, and why? Required (no default): a default of "nothing hidden"
    /// would be fail-open, so every module must decide, even if the answer is always `None`. Like `decide`, it never reads
    /// `who.claimed()`.
    fn hidden(&self, who: &Context, record: &str, field: &str) -> Option<HiddenReason>;

    /// Does `who` see the record `record` at all? Asked on EVERY path that touches a record (get, update, delete, restore, purge, the
    /// parent resolve of an owned part, the page, the count): a record that is [`Seen::Hidden`] is answered EXACTLY as a record that
    /// does not exist (`not-found`, no oracle), and counts are cut at the query. `decide` of a rule that names a record asks this
    /// same method, so what a rule allows and what it shows cannot disagree. Like `decide`, it never reads `who.claimed()`.
    ///
    /// The default is [`Seen::Visible`]: a rule that hides nothing by record keeps its answers (additive, §7a.13). A rule that hides
    /// records (a group that is sensitive for an asking AI) overrides it; the floor stays in that rule's own code.
    fn sees(&self, who: &Context, record: &str) -> Seen {
        let _ = (who, record);
        Seen::Visible
    }
}

/// Pattern: Result Object - whether a record shows to the asker at all (the answer of [`RightsRules::sees`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Seen {
    /// The record shows (its fields still go through [`RightsRules::hidden`]).
    Visible,
    /// The record is not shown: the asker gets the answer of a record that does not exist.
    Hidden,
}

impl Seen {
    /// Whether the record shows.
    #[must_use]
    pub fn is_visible(self) -> bool {
        self == Self::Visible
    }
}

/// Pattern: Result Object - the answer of the rights rules: the four answers of the decision standard, with [`Allowed`] as the yes
/// and [`Denied`] as the no. A `Denied` becomes `form-source-forbidden` 403.
///
/// Fail-closed: decide only with [`Ruling::granted`] (never `match ... { _ => allow }`).
pub type Verdict = Ruling<Allowed, Denied>;

/// Pattern: Value Object - why a field is hidden (`HiddenReason` of `formsource.capnp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HiddenReason {
    /// The asking person has no right to the field.
    NoRight,
    /// The field is sensitive.
    Sensitive,
}
