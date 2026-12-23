//! What a program says about itself.
//!
//! Pattern: Value Object - given by the program at `introduce`, not proven; it counts for history and undo, never for rights.

/// Pattern: Value Object - what a program says about itself (`introduce`): given, not proven.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Claimed {
    /// `AppStream` id of the program; empty allowed.
    pub program: String,
    /// Instance of the program (process/window); empty allowed.
    pub instance: String,
    /// Device key (later the iroh `NodeId`), never a display name; empty allowed.
    pub device: String,
}

impl Claimed {
    /// A claim of program, instance and device.
    #[must_use]
    pub fn new(program: &str, instance: &str, device: &str) -> Self {
        Self {
            program: program.into(),
            instance: instance.into(),
            device: device.into(),
        }
    }
}
