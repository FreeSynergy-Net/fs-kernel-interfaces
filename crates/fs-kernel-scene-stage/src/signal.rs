//! Pattern: Observer (polled) - a fact the simulation reports, as a value.
//!
//! What the engine reports.

use fs_kernel_interfaces::module::Value;

/// Something that happened on the stage. It states a fact of the simulation, never a meaning: "the ball touches the goal sensor",
/// not "goal".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Signal {
    /// What happened (one of [`crate::vocabulary::signal`], or a key a plugin adds).
    pub key: String,
    /// The identity of the object it happened to.
    pub node: String,
    /// The kind of that object (the `scene.of` the renderer wrote).
    pub of: String,
    /// The identity of a second object, if two are involved; else empty.
    pub other: String,
    /// Details by field name.
    pub values: Vec<Value>,
}
