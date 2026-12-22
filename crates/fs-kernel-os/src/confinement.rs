//! Confining the running process: what a program that parses untrusted files may still reach.
//!
//! Pattern: Strategy (one per operating system: Landlock on Linux, a job object on Windows) - the trait is the standard, the
//! adapters live where their OS libraries live (today `fs-lib-scene-split`). A way that cannot confine says so in its
//! [`ConfinementReport`]; it never pretends. A family that has no way declares the part away ([`crate::Offered::Away`]).

use crate::{ConfinementPlan, ConfinementRefused, ConfinementReport};

/// Pattern: Strategy - one way to confine the RUNNING process (it cannot be undone).
///
/// The process asks it once, early: after it holds what it needs (its line to the host) and before it parses anything it did
/// not write. An implementation refuses a plan that breaks a floor ([`ConfinementPlan::check`]) and a system below the plan's
/// minimum ([`ConfinementPlan::minimum_met`]); it says what took effect and what did not.
pub trait Confinement: Send + Sync {
    /// Put the running process into the confinement of `plan`, and say what took effect.
    ///
    /// # Errors
    /// [`ConfinementRefused`]: the plan breaks a floor, the system is below the minimum, other threads run, or the system refused.
    fn confine(&self, plan: &ConfinementPlan) -> Result<ConfinementReport, ConfinementRefused>;
}
