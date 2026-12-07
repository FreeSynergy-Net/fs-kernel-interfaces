//! What a format hands back from reading a file, and the rules that result must keep before anything is sent.
//!
//! Pattern: Value Object ([`Made`], [`Reading`]) + Specification ([`Reading::breaches`]). The output of a format is
//! the attack surface: whatever it asks for runs with the rights of the person who clicked Import. So the shape
//! itself only lets it ADD - a [`Made`] cannot name an existing record - and the receiving end checks the whole
//! reading before the first command.

use fs_kernel_formats::KindKey;

use super::Command;
use crate::module::Value;

/// The bounds of one reading, as the host TELLS them to the format so it can stop early with
/// [`FormatProblem::TooLarge`]. They are not what protects the host: the host hands in a reader that ends at the
/// byte bound and a writer that takes no more than its bound ([`BoundedWriter`]), and counts what comes back. A
/// format that ignores this value gains nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReadLimits {
    /// At most this many bytes are in the reader.
    pub bytes: u64,
    /// At most this many things may be made.
    pub made: usize,
}

impl ReadLimits {
    /// Limits for one reading.
    #[must_use]
    pub const fn new(bytes: u64, made: usize) -> Self {
        Self { bytes, made }
    }
}

/// Something of the file (or of the tree) that was left out, with the reason. Nothing is dropped silently: the person
/// sees the list before anything is sent, and after an export.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LeftOut {
    /// What it was, as far as it could be named (a part of the file, a field); empty when it had no name.
    pub what: String,
    /// Why it was left out, one line.
    pub reason: String,
}

impl LeftOut {
    /// One thing that was left out.
    #[must_use]
    pub fn new(what: &str, reason: &str) -> Self {
        Self {
            what: what.into(),
            reason: reason.into(),
        }
    }
}

/// The function words a reading may NEVER use, whatever a list allows: they take away, bring back, or change who
/// belongs or where a thing stands. An import only adds.
pub const NEVER_IMPORTED: [&str; 4] = ["delete", "purge", "restore", "move"];

/// Pattern: Value Object – ONE thing a reading makes: a new record, or something added to a record that THIS reading
/// made. It has no field for the id of an existing record, so a file cannot name one: a reading cannot change, delete
/// or re-file what is already there. (Bringing a file onto existing records - re-import, sync - is a later function
/// with its own review.)
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Made {
    /// Its number in this reading; each number once. The receiving end keeps the id the module gave for it.
    pub place: u32,
    /// The function word (`create`, or an adding word the kind declares for import, such as `block.append`).
    pub word: String,
    /// The EARLIER thing of this reading it is added to; `None` = a new record of its own.
    pub onto: Option<u32>,
    /// The fields, by the field names of the module.
    pub values: Vec<Value>,
}

impl Made {
    /// A new record of its own at `place`, made with the word `create`.
    #[must_use]
    pub fn record(place: u32) -> Self {
        Self {
            place,
            word: "create".into(),
            onto: None,
            values: Vec::new(),
        }
    }

    /// Something added with `word` to the thing this reading made at `onto`.
    #[must_use]
    pub fn added(place: u32, word: &str, onto: u32) -> Self {
        Self {
            place,
            word: word.into(),
            onto: Some(onto),
            values: Vec::new(),
        }
    }

    /// The same thing with the field `path` = `text`.
    #[must_use]
    pub fn with(mut self, path: &str, text: &str) -> Self {
        self.values.push(Value::new(path, text));
        self
    }

    /// The command for it: `<kind>.<word>`, on the record the module made for [`Made::onto`] (the receiving end hands
    /// in that id; a format never does). The ONE place where the key of an imported command is spelled. The command
    /// has no sender; the receiving end stamps it.
    #[must_use]
    pub fn command(&self, kind: &KindKey, activity: &str, onto_record: Option<&str>) -> Command {
        let key = format!("{}.{}", kind.as_str(), self.word);
        let mut command = Command::new(kind.as_str(), activity, &key);
        if let Some(record) = onto_record {
            command = command.on(record);
        }
        command.what.args.clone_from(&self.values);
        command
    }
}

/// Why a reading is refused as a whole.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReadingBreach {
    /// A word that is not in the list of import words of the kind.
    WordNotAllowed(String),
    /// A word of [`NEVER_IMPORTED`], or a word about members.
    WordNeverImported(String),
    /// A place that is used twice.
    PlaceTwice(u32),
    /// `onto` names a place that this reading did not make BEFORE it.
    OntoUnknown(u32),
    /// More things than the bound allows.
    TooMany,
}

/// What reading gave: the things to make, in order, and what was left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reading {
    /// What the reading makes, in the order it must be made.
    pub made: Vec<Made>,
    /// What the format could not carry into our model.
    pub left_out: Vec<LeftOut>,
}

impl Reading {
    /// Every breach of the rules of a reading; empty = it may be sent. The receiving end calls this BEFORE the first
    /// command and refuses the whole reading on one breach - nothing of a file that tried is applied.
    ///
    /// `allowed` are the import words of the kind (from the function-set data: `create` and the adding words the kind
    /// declares for import). Rules: every word is allowed; no word of [`NEVER_IMPORTED`] and no word about members
    /// (`member.…`), even when a list names it; every place once; `onto` names an earlier place of this reading; at
    /// most `limits.made` things.
    #[must_use]
    pub fn breaches(&self, allowed: &[&str], limits: ReadLimits) -> Vec<ReadingBreach> {
        let mut breaches = Vec::new();
        let mut seen: Vec<u32> = Vec::new();
        if self.made.len() > limits.made {
            breaches.push(ReadingBreach::TooMany);
        }
        for one in &self.made {
            let word = one.word.as_str();
            if NEVER_IMPORTED.contains(&word)
                || word
                    .split('.')
                    .any(|part| part == "member" || NEVER_IMPORTED.contains(&part))
            {
                breaches.push(ReadingBreach::WordNeverImported(one.word.clone()));
            } else if !allowed.contains(&word) {
                breaches.push(ReadingBreach::WordNotAllowed(one.word.clone()));
            }
            if let Some(onto) = one.onto
                && !seen.contains(&onto)
            {
                breaches.push(ReadingBreach::OntoUnknown(onto));
            }
            if seen.contains(&one.place) {
                breaches.push(ReadingBreach::PlaceTwice(one.place));
            }
            seen.push(one.place);
        }
        breaches
    }
}
