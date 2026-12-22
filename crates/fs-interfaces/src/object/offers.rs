//! What a record may be offered: the answer of the resolved kind, read by every frontend.
//!
//! Pattern: Result Object - the resolved kind answers once, per word, one of three things ([`Resolved`]); [`Offers`] is what
//! stays: the words offered (each with the workflow it starts) and the words shown locked (each with the reason). A word the
//! kind does not carry at all (`absent`) is not in it, so nothing can offer it by mistake.

use fs_kernel_decision::Needed;
use fs_kernel_types::ObjectName;
use fs_kernel_types::contract_name::{CommandWord, WorkflowName};

/// Pattern: Value Object - one word that may be used, and the workflow it starts (never a command by a special path).
/// An offer is NEVER a permission: it is what was true when the answer was resolved; the door decides again at invoke, and a word whose right is gone meanwhile is refused.
/// This is the action offer; it is not the catalog offer (`Offer` of `fs-kernel-catalogs`, an offer of a package).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    word: CommandWord,
    workflow: WorkflowName,
}

impl Offer {
    /// The word `word` starts the workflow `workflow`.
    #[must_use]
    pub fn new(word: CommandWord, workflow: WorkflowName) -> Self {
        Self { word, workflow }
    }

    /// The word.
    #[must_use]
    pub fn word(&self) -> &CommandWord {
        &self.word
    }

    /// The workflow the word starts.
    #[must_use]
    pub fn workflow(&self) -> &WorkflowName {
        &self.workflow
    }
}

/// Pattern: Value Object - one word that is shown but cannot be used now: the rights of the asker or the state of the record
/// forbid it. The reason is the NAME of a text object (the frontend shows it in the language of the person), never a bare string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Locked {
    word: CommandWord,
    reason: ObjectName,
    missing: Vec<Needed>,
}

impl Locked {
    /// The word `word` is locked, because of `reason`.
    #[must_use]
    pub fn new(word: CommandWord, reason: ObjectName) -> Self {
        Self {
            word,
            reason,
            missing: Vec::new(),
        }
    }

    /// And what it waits for to open (the things of the decision standard), in the order given.
    #[must_use]
    pub fn lacking(mut self, missing: impl IntoIterator<Item = Needed>) -> Self {
        self.missing.extend(missing);
        self
    }

    /// The word.
    #[must_use]
    pub fn word(&self) -> &CommandWord {
        &self.word
    }

    /// The name of the text object that says why.
    #[must_use]
    pub fn reason(&self) -> &ObjectName {
        &self.reason
    }

    /// What it waits for, if the resolver knows; empty when nothing can open it.
    #[must_use]
    pub fn missing(&self) -> &[Needed] {
        &self.missing
    }
}

/// Pattern: Value Object - the answer of the resolved kind for ONE word. Only the resolver builds these; the closed set of
/// three is read in one place ([`Offers::from_resolved`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolved {
    /// The word may be used.
    Offered(Offer),
    /// The word is shown, locked, with the reason.
    Locked(Locked),
    /// The kind does not carry the word: it is never shown.
    Absent(CommandWord),
}

/// What one word came to: the three answers ordered by how much they hide (an absent word hides everything).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    Offered(Offer),
    Locked(Locked),
}

impl Entry {
    fn word(&self) -> &CommandWord {
        match self {
            Self::Offered(offer) => offer.word(),
            Self::Locked(locked) => locked.word(),
        }
    }
}

/// Pattern: Result Object - the offers of one kind (and record) for the asker: ordered as the resolver gave them, each word
/// once, offered or locked, never both, never absent. Nothing walks the graph at click time: this is the whole answer.
/// Never a permission: it carries no right and grants nothing; the door decides again at invoke (a stale offer is refused there).
/// Not the catalog offer: these are the actions on a record, not the packages a catalog offers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offers {
    entries: Vec<Entry>,
}

impl Offers {
    /// No word at all (a kind that carries nothing).
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The offers from the resolved answers, in the order given. A word is kept at the place where it first appears; when it is
    /// answered more than once the safer answer wins: absent over locked over offered (fail closed).
    #[must_use]
    pub fn from_resolved(answers: impl IntoIterator<Item = Resolved>) -> Self {
        let mut entries: Vec<Entry> = Vec::new();
        let mut absent: Vec<CommandWord> = Vec::new();
        for answer in answers {
            match answer {
                Resolved::Absent(word) => absent.push(word),
                Resolved::Locked(locked) => Self::settle(&mut entries, Entry::Locked(locked)),
                Resolved::Offered(offer) => Self::settle(&mut entries, Entry::Offered(offer)),
            }
        }
        entries.retain(|entry| !absent.contains(entry.word()));
        Self { entries }
    }

    fn settle(entries: &mut Vec<Entry>, entry: Entry) {
        match entries.iter().position(|held| held.word() == entry.word()) {
            None => entries.push(entry),
            Some(at) => {
                if matches!(entry, Entry::Locked(_)) && matches!(entries[at], Entry::Offered(_)) {
                    entries[at] = entry;
                }
            }
        }
    }

    /// The words that may be used, in order.
    pub fn offered(&self) -> impl Iterator<Item = &Offer> {
        self.entries.iter().filter_map(|entry| match entry {
            Entry::Offered(offer) => Some(offer),
            Entry::Locked(_) => None,
        })
    }

    /// The words shown locked, in order.
    pub fn locked(&self) -> impl Iterator<Item = &Locked> {
        self.entries.iter().filter_map(|entry| match entry {
            Entry::Locked(locked) => Some(locked),
            Entry::Offered(_) => None,
        })
    }

    /// The workflow `word` starts; `None` when the word is locked or not carried.
    #[must_use]
    pub fn workflow_of(&self, word: &CommandWord) -> Option<&WorkflowName> {
        self.offered()
            .find(|offer| offer.word() == word)
            .map(Offer::workflow)
    }

    /// Why `word` is locked; `None` when it is offered or not carried.
    #[must_use]
    pub fn reason_of(&self, word: &CommandWord) -> Option<&ObjectName> {
        self.locked()
            .find(|locked| locked.word() == word)
            .map(Locked::reason)
    }
}
