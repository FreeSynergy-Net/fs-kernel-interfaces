//! A name of the contract: text that was checked once, at the edge, and is an object from there on.
//!
//! Pattern: Value Object under a Layer Supertype ([`CheckedName`]) - every name of the object model (kind, later command key and
//! activity) is a kind of this one thing; only its form differs. Deviation from `fs_types::BasicValue`, the nearest base: a
//! `BasicValue` is a field type of `types.capnp` (it has a `BasicType`); a name of the contract is no field type. The shape
//! (`parse` -> `TypeProblem`) is the same.

use fs_types::TypeProblem;

use crate::module::Refusal;

/// Pattern: Layer Supertype - what every checked name of the contract is: parsed once, then read as written.
pub trait CheckedName: Sized + Clone + Eq + std::hash::Hash + Ord + std::fmt::Display {
    /// The name `text`, kept exactly as written (no trimming, no change of case).
    ///
    /// # Errors
    /// `Empty`, `TooLong`, `Character`: `text` does not have the form of this name.
    fn parse(text: &str) -> Result<Self, TypeProblem>;

    /// The name as text, for the outer edge only (wire, file, database column, message).
    fn as_str(&self) -> &str;

    /// [`CheckedName::parse`] at the edge of a module: the ONE place a bad name becomes a refusal.
    ///
    /// # Errors
    /// `bad-arguments` 400. The refusal does not repeat `text`.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    fn at_edge(text: &str) -> Result<Self, Refusal> {
        let _ = text;
        todo!("0.7.0 package 1: map TypeProblem to `bad-arguments`")
    }
}
