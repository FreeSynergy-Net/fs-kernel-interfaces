//! The command keys the wrapper asks the rules under for what is no declared command of a module.
//!
//! Pattern: Constant Interface in ONE place - the door (`fs_rpc::Guarded`) and every [`RightsRules`](super::RightsRules)
//! compare exactly these words; neither writes its own literal. Deviation: plain constants, no trait.

/// The rules are asked under this key before a record is read (`page`, `blob`, `tree`).
pub const READ_COMMAND: &str = "form.read";
/// The key for following changes (`watch`, `changes`).
pub const WATCH_COMMAND: &str = "change.watch";
/// The key for taking a change back (`revert`).
pub const REVERT_COMMAND: &str = "change.revert";
/// The key for starting a run.
pub const START_COMMAND: &str = "run.start";
