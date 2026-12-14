//! The Rust side of the contract `board` (`schema/board.capnp`, draft): the two places where a board varies.
//!
//! Pattern: Strategy in a Registry - where the cards come from ([`CardSource`], key = kind) and where the columns come from
//! ([`ColumnSource`], key = name of the source) are objects in the one [`Registry`](crate::object::Registry); a new kind or a new
//! column source is a new object and one `register` call. Deviation: none.
//!
//! Deliberately NOT here: the stored board and its hand order (module `board`), any implementation, the answer to a move (it is
//! appended to [`ColumnSource`] when the answer type has moved to the kernel), and the screen side (component port).

mod card;
mod column;
#[cfg(feature = "conformance")]
pub mod conformance;
#[cfg(feature = "conformance")]
pub mod fake;

pub use self::card::{Card, CardAsk, CardPage, CardSource};
pub use self::column::{Column, ColumnAsk, ColumnSource, Source};
