//! The small checked words of a catalog: parsed ONCE at the edge, read as written afterwards.
//!
//! Pattern: Value Object (parse, don't validate; no `Default`, there is no empty word). Each is a key object of the catalog, not a
//! bare `String`: a text-object NAME, an activity, a parameter path, a scope, a set name, a choice key.

use std::fmt;

/// A text is no such word (empty, too long or a character the word does not allow).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAWord;

impl fmt::Display for NotAWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a catalog word")
    }
}

impl std::error::Error for NotAWord {}

fn check(text: &str, max: usize, first: fn(u8) -> bool, inside: fn(u8) -> bool) -> bool {
    text.bytes().next().is_some_and(first) && text.len() <= max && text.bytes().all(inside)
}

fn graph(b: u8) -> bool {
    b.is_ascii_graphic()
}
fn alpha(b: u8) -> bool {
    b.is_ascii_alphabetic()
}
fn alnum(b: u8) -> bool {
    b.is_ascii_alphanumeric()
}
fn lower(b: u8) -> bool {
    b.is_ascii_lowercase()
}
fn kebab(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'
}
fn dotted(b: u8) -> bool {
    kebab(b) || b == b'.'
}
fn printable(b: u8) -> bool {
    !b.is_ascii_control()
}

macro_rules! catalog_word {
    ($(#[$doc:meta])* $name:ident, $max:expr, $first:expr, $inside:expr) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            /// Reads `text` once.
            ///
            /// # Errors
            /// [`NotAWord`] when the text is empty, too long or has a character the word does not allow.
            pub fn parse(text: &str) -> Result<Self, NotAWord> {
                check(text, $max, $first, $inside)
                    .then(|| Self(text.to_owned()))
                    .ok_or(NotAWord)
            }

            /// The word as written.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

catalog_word!(
    /// The NAME of a text object (`person.cmd.me-create`): no space, no control character, at most 128 bytes.
    TextName,
    128,
    graph,
    graph
);
catalog_word!(
    /// The AS2 activity of a command (`Create`, `Update`): a letter, then letters and digits, at most 64 bytes.
    ActivityWord,
    64,
    alpha,
    alnum
);
catalog_word!(
    /// The path of a parameter (`name`, `all-day`), also the name a `sees`, `one_of` and `context` entry refers to: no space, at most 128 bytes.
    ParamPath,
    128,
    graph,
    graph
);
catalog_word!(
    /// A scope or provided word (`own-contract`, `tasks`): `[a-z][a-z0-9-]*`, at most 64 bytes.
    ScopeWord,
    64,
    lower,
    kebab
);
catalog_word!(
    /// The name of a function set (`records.read`): `[a-z][a-z0-9.-]*`, at most 64 bytes.
    SetName,
    64,
    lower,
    dotted
);
catalog_word!(
    /// One key of a choice field (`needs-action`): no space, at most 128 bytes.
    ChoiceWord,
    128,
    graph,
    graph
);
catalog_word!(
    /// The marker line of a generated file (`by fs-blueprint commands ...: do not edit`): one line, at most 256 bytes.
    MarkerLine,
    256,
    printable,
    printable
);

/// The `call` of a command: text that is NEVER interpreted, run or parsed by this crate (a note of how the module answers; the wrapper dispatches by the command key only).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallText(String);

impl CallText {
    /// Keeps `text` as written.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The text as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A checked count of a ceiling (`max_parts`, `sees_limits.hops`, `sees_limits.scan`): a whole number from 1. The object host clamps it under its own floor; a catalog never says "no limit" with 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LimitCount(u32);

impl LimitCount {
    /// `n` as a count; `None` for 0.
    #[must_use]
    pub fn new(n: u32) -> Option<Self> {
        (n > 0).then_some(Self(n))
    }

    /// The count.
    #[must_use]
    pub fn get(self) -> u32 {
        self.0
    }
}

/// The mark of a field that is secret (`"secret": true`): written only when set; `false` is the same as no mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecretMark;
