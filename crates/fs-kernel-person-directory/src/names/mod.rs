//! The narrow names read of the person module: `people.names.get` and `people.names.find` (0.6.19).
//!
//! Pattern: Value Object (typed answers, parsed and encoded once at the outer edge; the producer's contract, a consumer such as
//! the group module only imports it).
//!
//! Two read commands answer ONLY a display name and, for `get`, the human/AI mark; never facts, supervision, contacts or notes.
//! The wire is UTF-8 text, one `key=value` per line (value = everything after the first `=`). `get`: `person=`, `name=`,
//! `agent=<yes|no|unknown>`. `find`: records (`person=`, `name=`) separated by ONE blank line and, when more pages follow, a
//! last block `cursor=<opaque>`; an empty page is the empty text. Files: `display_name.rs`, `answer.rs` (get), `page.rs` (find),
//! `lines.rs` (the one line reader), `error.rs`.

mod answer;
mod display_name;
mod error;
mod lines;
mod page;

pub use answer::PersonNamesAnswer;
pub use display_name::DisplayName;
pub use error::NamesWireError;
pub use page::{PersonName, PersonNamesPage};

/// The command key of the one-person read.
pub const COMMAND_NAMES_GET: &str = "people.names.get";
/// The command key of the paged name search.
pub const COMMAND_NAMES_FIND: &str = "people.names.find";
