//! A card and the port that reads the cards of one kind from the module that owns it.
//!
//! Pattern: Parameter Object ([`CardAsk`]) + Value Object ([`Card`], [`CardPage`]) + Strategy ([`CardSource`]).

use crate::module::{Context, HiddenField, Refusal, Value};
use crate::object::{Disclosure, Keyed, ObjectRef, Reply};

use super::Source;

/// Pattern: Parameter Object - which cards are asked, by whom.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct CardAsk<'a> {
    /// The asker, from the connection: the cards are read for this one, never with the rights of the board module.
    pub who: &'a Context,
    /// Kind, filter and the field `by`.
    pub source: &'a Source,
    /// The fields the form asks for; nothing by default (fail closed).
    pub asked: Disclosure,
    /// The cursor of the last page; empty at the start.
    pub cursor: &'a str,
    /// At most this many; 0 = the default of the owner module.
    pub limit: u32,
}

impl<'a> CardAsk<'a> {
    /// The first page of `source` for `who`: no fields, the default size.
    #[must_use]
    pub fn new(who: &'a Context, source: &'a Source) -> Self {
        Self {
            who,
            source,
            asked: Disclosure::default(),
            cursor: "",
            limit: 0,
        }
    }

    /// Asking for the fields `asked`.
    #[must_use]
    pub fn asking(mut self, asked: Disclosure) -> Self {
        self.asked = asked;
        self
    }

    /// At most `limit` cards after `cursor`.
    #[must_use]
    pub fn page(mut self, cursor: &'a str, limit: u32) -> Self {
        self.cursor = cursor;
        self.limit = limit;
        self
    }
}

/// Pattern: Value Object - one card as read now: the reference, the value that picks the column, the fields that are given.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Card {
    /// Kind and identity.
    pub object: ObjectRef,
    /// The value of the field [`Source::by`]; empty = the object has none (or it is not given to this asker).
    pub value: String,
    /// The fields that are given.
    pub values: Vec<Value>,
    /// Fields that were asked but are not given, and why.
    pub hidden: Vec<HiddenField>,
}

impl Card {
    /// The card of `object` with `value`, without fields.
    #[must_use]
    pub fn new(object: ObjectRef, value: &str) -> Self {
        Self {
            object,
            value: value.into(),
            values: Vec::new(),
            hidden: Vec::new(),
        }
    }
}

/// Pattern: Value Object - one page of cards.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct CardPage {
    /// The cards, in the order of the owner module.
    pub cards: Vec<Card>,
    /// The cursor of the next page; empty = last page.
    pub next: String,
}

impl CardPage {
    /// The `cards`, with the cursor `next`.
    #[must_use]
    pub fn new(cards: Vec<Card>, next: &str) -> Self {
        Self {
            cards,
            next: next.into(),
        }
    }
}

/// Pattern: Strategy (in a Registry) - reads the cards of ONE kind from its owner module; [`Keyed::key`] is the kind exactly as
/// [`Source::kind`] names it. A card the asker may not see is absent from the page and from every count.
///
/// Local on purpose (no `Send + Sync`): it answers with the local [`Reply`](crate::object::Reply) in the module's `LocalSet`.
///
/// Two questions, apart: [`CardSource::serves`] ("would you serve this source at all?") has no asker and gives no future;
/// [`CardSource::cards`] reads for one asker. `serves` has no default body, so every source answers it itself:
///
/// ```compile_fail,E0046
/// use fs_kernel_interfaces::board::{CardAsk, CardPage, CardSource};
/// use fs_kernel_interfaces::object::{Keyed, Reply};
/// struct Silent;
/// impl Keyed for Silent {
///     fn key(&self) -> &str {
///         "Task"
///     }
/// }
/// impl CardSource for Silent {
///     fn cards<'a>(&'a self, _ask: CardAsk<'a>) -> Reply<'a, CardPage> {
///         Box::pin(async { Ok(CardPage::default()) })
///     }
/// }
/// ```
pub trait CardSource: Keyed {
    /// Whether this source serves `source` at all: its kind, its filter and the field `by`. The refusal is the one
    /// [`CardSource::cards`] gives for the same source, and the answer is the same for everybody.
    ///
    /// Pure: no [`Context`], no store handle in the signature, nothing is read. Honest limit: what a source keeps in
    /// `self` is not hidden from it by the type; an implementation must not touch it here.
    ///
    /// # Errors
    /// The source cannot be served (unknown filter leaf, unknown `by`).
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    fn serves(&self, source: &Source) -> Result<(), Refusal>;

    /// One page of cards.
    fn cards<'a>(&'a self, ask: CardAsk<'a>) -> Reply<'a, CardPage>;
}
