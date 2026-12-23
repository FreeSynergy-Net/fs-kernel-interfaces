//! The held peer of a connection: "this peer IS the declared binary".
//!
//! Pattern: Strategy (port). The door asks it before EVERY privileged call and names only this trait: the OS crate (`fs-os-linux`:
//! `PeerHold`, a pidfd; `fs-os-windows` later: a process handle) implements it and the root wires it, so no kernel crate names an OS crate.
//! The answer is never cached by the door: it is asked again every time. Fail closed: "cannot prove" is no seat.

use crate::{DeclaredBinary, OsRefusal};

/// Pattern: Strategy - a peer process that the OS holds by a handle (never by a bare number).
pub trait HeldPeer: Send + Sync {
    /// Whether the held peer is the declared binary of an installed package: the file it runs is the file that was proved, and the process
    /// is still the one that was held.
    ///
    /// # Errors
    /// The peer is not the declared binary, or the system cannot prove it, or the peer ended or changed while it was looked at.
    fn is_declared(&self, declared: &DeclaredBinary) -> Result<(), OsRefusal>;
}
