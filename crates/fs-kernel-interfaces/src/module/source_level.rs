//! The level of a module as a source of forms.
//!
//! Pattern: Value Object - which rows of `formsource.capnp` a module serves. A protocol number given its own type, so it is
//! never mixed up with another number; it is no stage of rights or trust and decides nothing about who may ask.

/// Pattern: Value Object - the own `FormSource` level of a module (cut module-kit KC-2). A higher level serves more of the
/// wire; levels only grow. No `Default`: a module says its level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceLevel(u32);

impl SourceLevel {
    /// The level read from the wire (or from the constant of the contract).
    #[must_use]
    pub const fn from_wire(number: u32) -> Self {
        Self(number)
    }

    /// The number for the wire.
    #[must_use]
    pub const fn wire(self) -> u32 {
        self.0
    }

    /// A source of this level serves what `needed` asks for.
    #[must_use]
    pub const fn serves(self, needed: Self) -> bool {
        self.0 >= needed.0
    }
}
