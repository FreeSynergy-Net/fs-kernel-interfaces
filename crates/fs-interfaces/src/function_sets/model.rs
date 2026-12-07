//! Pattern: Value Object – the words of the function sets: a function, a set (Composite: it includes sets), a fault of
//! the file, and the fixed names beside them.

use std::fmt;

use crate::object::Keyed;

/// The list as written in `data/function-sets.txt`, for programs that read the file themselves.
pub const SOURCE: &str = include_str!("../../data/function-sets.txt");

/// The topic of the set names in `capabilities.txt` (`set.records`).
pub const CAPABILITY_TOPIC: &str = "set.";

/// The key of the ONE setting that says whether `delete` goes into the trash by default (user, 07.12.2026: "yes, but
/// you can change it in the settings"). The value lives in the settings module; switched off, `delete` is final and the
/// host asks first. It changes only what `delete` does: `restore` and `purge` stay functions of `records.trash`.
pub const SETTING_DELETE_INTO_TRASH: &str = "records.delete-into-trash";
/// The default of [`SETTING_DELETE_INTO_TRASH`]: into the trash.
pub const DELETE_INTO_TRASH_DEFAULT: bool = true;

/// The words the file may write for what a function does to the data; the same words as `"access"` in `commands.json`.
pub const ACCESS_WORDS: [&str; 3] = ["read", "write", "delete"];

/// The name of a set in `capabilities.txt` (`records.trash` gives `set.records.trash`).
#[must_use]
pub fn capability_of(set: &str) -> String {
    format!("{CAPABILITY_TOPIC}{set}")
}

/// Pattern: Value Object – one function of a set: a named place with a fixed meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Function {
    /// The word (`create`, `member.add`); the command key of a kind is `<kind>.<word>`.
    pub word: String,
    /// What it does to the data: one of [`ACCESS_WORDS`].
    pub access: String,
    /// The word of the function that takes it back (`delete` names `restore`); `None` = it cannot be taken back.
    pub reverts: Option<String>,
    /// The version of the set it came with.
    pub since: u32,
}

/// Pattern: Composite – one function set: its own functions and the sets it includes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FunctionSet {
    /// The name (`records`, `records.trash`).
    pub name: String,
    /// The version: a whole number, raised by every function that is added. No stage of trust.
    pub version: u32,
    /// Its own functions, in file order.
    pub functions: Vec<Function>,
    /// The sets it includes, by name.
    pub includes: Vec<String>,
}

impl Keyed for FunctionSet {
    fn key(&self) -> &str {
        &self.name
    }
}

/// One thing wrong in the file. The file is refused as a whole: nobody works with half a list.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Fault {
    /// The line in the file, counted from 1; `0` for a fault of the whole (a cycle, a missing set).
    pub line: usize,
    /// A fixed code (`function-sets-cycle`) for messages and tests.
    pub code: &'static str,
    /// What it is about (a set, a word).
    pub about: String,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (line {}): {}", self.code, self.line, self.about)
    }
}
