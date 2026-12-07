//! "Can I open this?" - the ONE question of the format directory and its three honest answers.
//!
//! Pattern: Value Objects around one pure decision ([`answer`]); the directory is the catalog itself (the offers that
//! are installed and the offers of every source), no second list. Deviation from the cut's sketch: the question is
//! asked with a [`Finding`], not with a file, bytes or an address - the host has already read the bounded head or
//! parsed the address; nothing in this crate does I/O. The three ways a thing arrives are arguments of the command
//! [`OPEN_ASK`], not variants here.
//!
//! Deliberately NOT here: detecting the type (leaf `fs-kernel-formats`), installing (`package.install` of the module
//! packages - there is no `open.load`), which Form shows an opened thing (the host joins an [`Opener`] with the forms
//! of its kind), drawing the raw view (one read-only component).

mod answer;
mod asked;
mod raw;
mod resolve;

pub use answer::{Answer, Known, Load, Opener, Reason};
pub use asked::{Asked, FACT_READS, FACT_WRITES, OPEN_ASK, OPEN_RAW, RAW_MARK, Want};
pub use raw::RawKind;
pub use resolve::{Here, Sources, answer};
