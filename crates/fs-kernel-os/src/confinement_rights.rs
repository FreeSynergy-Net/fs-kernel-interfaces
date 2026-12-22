//! Pattern: Value Object - what a confined process may do with a device node. The floor is the LEAST set; a wider one is refused.

use crate::ConfinementRefused;

/// What the process may do with a device: read, write and ioctl (a graphics node needs exactly these). Making, removing, truncating or
/// re-linking files beneath a device folder (`/dev/dri`) is never given: the four wider rights exist so that a plan asking for them is
/// REFUSED in words, never silently narrowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct DeviceRights {
    /// Read the node, and list a device folder (`/dev/dri`; the graphics stack finds its card that way).
    pub read: bool,
    /// Write the node.
    pub write: bool,
    /// Send ioctl requests to the node.
    pub ioctl: bool,
    /// Make a file, folder or link beneath it (never).
    pub make: bool,
    /// Remove a file or folder beneath it (never).
    pub remove: bool,
    /// Truncate it (never).
    pub truncate: bool,
    /// Re-link or move a file across it (never).
    pub refer: bool,
}

impl DeviceRights {
    /// The least rights a graphics device needs: read, write, ioctl.
    #[must_use]
    pub const fn least() -> Self {
        Self {
            read: true,
            write: true,
            ioctl: true,
            make: false,
            remove: false,
            truncate: false,
            refer: false,
        }
    }

    /// The floor: no right beyond read, write and ioctl.
    ///
    /// # Errors
    /// [`ConfinementRefused::Rights`] naming the first wider right.
    pub fn check(&self) -> Result<(), ConfinementRefused> {
        let wider = [
            (self.make, "make"),
            (self.remove, "remove"),
            (self.truncate, "truncate"),
            (self.refer, "refer"),
        ];
        match wider.iter().find(|(given, _)| *given) {
            Some((_, name)) => Err(ConfinementRefused::Rights(name)),
            None => Ok(()),
        }
    }
}
