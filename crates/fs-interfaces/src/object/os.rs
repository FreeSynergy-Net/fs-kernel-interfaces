//! The operating system behind one interface: install, update, list files.
//!
//! Pattern: Strategy in a Registry (Abstract Factory by host) - one backend object per package format or platform (`rpm`, `flatpak`,
//! `msi`, `apk` ...); the registry picks the one that fits the host. Deviation: an OS function is a command (`package.install`,
//! `package.update`, `files.list` of `capabilities.txt`), not a trait method, so a new function changes no backend that does not
//! serve it. A `cfg(target_os)` lives only inside the crate of one backend, never in a chain.

use crate::module::{Applied, Value};

use super::{Keyed, Reply, Stamped};

/// Pattern: Value Object - what the machine is; read once at start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Host {
    /// The platform triplet (`x86_64-unknown-linux-gnu`).
    pub triplet: String,
    /// More facts by name (`os-release.id`, `package-manager`), as text.
    pub facts: Vec<Value>,
}

impl Host {
    /// The host `triplet` with `facts`.
    #[must_use]
    pub fn new(triplet: &str, facts: Vec<Value>) -> Self {
        Self {
            triplet: triplet.into(),
            facts,
        }
    }
}

/// Pattern: Strategy - ONE way to reach the operating system ([`Keyed::key`] = the format or platform).
/// The package formats themselves come from the catalog; this is only the door.
pub trait OsBackend: Keyed {
    /// Whether this backend works on `host`.
    fn fits(&self, host: &Host) -> bool;

    /// Whether it serves the command `key` (`package.install`).
    fn serves(&self, key: &str) -> bool;

    /// Run the command. The rules were asked before (a write to the system is never open to an unproven sender).
    fn run<'a>(&'a self, sent: &'a Stamped) -> Reply<'a, Applied>;
}
