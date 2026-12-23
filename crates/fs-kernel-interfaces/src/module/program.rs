//! Which program asks: the name a door writes into a [`Context`](super::Context).
//!
//! Pattern: Value Object under a Layer Supertype (`fs_kernel_types::CheckedName`) - checked once at the edge, then read as written.
//! The form is the one of the program name of the settings (`fs-settings` `ProgramName`): the SHORT name (`calendars`, never
//! `fs-calendars`), so one program has one value wherever a right or a stored value is tied to it. `fs-settings` takes this
//! one later (card).

use fs_kernel_types::{CheckedName, TypeProblem};

/// The longest name of a program, in bytes.
pub const PROGRAM_NAME_MAX: usize = 32;

/// The prefix of a package or folder name that is not part of the program's name.
const PREFIX: &str = "fs-";

/// Pattern: Value Object - the short name of a program: 1 to [`PROGRAM_NAME_MAX`] bytes of lower-case ASCII letters, digits
/// and `-`, the first and the last a letter or digit, no `--`. It does not begin with `fs-`, and it is neither `language`
/// nor a Windows device name (`con`, `com1` ...), because the name becomes a folder. No `Default`: there is no empty
/// program, "no program" is the absence of the value.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProgramName {
    name: String,
}

impl ProgramName {
    /// The program of an installed name, as a folder or package carries it: ONE leading `fs-` is cut off, the rest is
    /// [`parse`](CheckedName::parse)d. `fs-calendars` and `calendars` are the same program.
    ///
    /// # Errors
    /// As [`parse`](CheckedName::parse), on what is left after the cut (`fs-fs-x` is refused).
    pub fn of_installed(text: &str) -> Result<Self, TypeProblem> {
        Self::parse(text.strip_prefix(PREFIX).unwrap_or(text))
    }
}

impl CheckedName for ProgramName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let (Some(first), Some(last)) = (text.bytes().next(), text.bytes().next_back()) else {
            return Err(TypeProblem::Empty);
        };
        if text.len() > PROGRAM_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let plain = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
        let formed = plain(first)
            && plain(last)
            && text.bytes().all(|b| plain(b) || b == b'-')
            && !text.contains("--");
        if !formed {
            return Err(TypeProblem::Character);
        }
        if text.starts_with(PREFIX) || reserved(text) {
            return Err(TypeProblem::NotInList);
        }
        Ok(Self {
            name: text.to_owned(),
        })
    }

    fn as_str(&self) -> &str {
        &self.name
    }
}

impl std::fmt::Display for ProgramName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

/// Words no program may be called: the old language file and the Windows device names.
fn reserved(name: &str) -> bool {
    let numbered = |stem: &str| {
        name.strip_prefix(stem)
            .is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']))
    };
    ["language", "con", "prn", "aux", "nul"].contains(&name) || numbered("com") || numbered("lpt")
}
