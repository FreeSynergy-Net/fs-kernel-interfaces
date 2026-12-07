//! The operating system behind one interface: install, update, list files.
//!
//! Pattern: Strategy in a Registry (Abstract Factory by host) - one backend object per package format or platform (`rpm`, `flatpak`,
//! `msi`, `apk` ...); the registry picks the one that fits the host. Deviation: an OS function is a command (`package.install`,
//! `package.update`, `files.list` of `capabilities.txt`), not a trait method, so a new function changes no backend that does not
//! serve it. A `cfg(target_os)` lives only inside the crate of one backend, never in a chain.
//!
//! A command is text. What is not text comes another way, and no backend takes it out of an argument:
//! - the bytes of a package and the proof that they were checked wait in the stage of the contract `signing`
//!   (`fs_kernel_signing::Stage`); `package.install` and `package.update` name the SHA-256 of the checked file, the
//!   backend asks the stage for it, measures the bytes against the proof and refuses when nothing waits there;
//! - cancelling is the withdrawal of what was staged; the backend asks between its steps and leaves the system as it was;
//! - the way back is a command of its own, `package.restore` (the record, and the version that was active before or
//!   none): the module sends it when a later step of an update fails. It is the way back of the SAME run, sent under
//!   the sender of the install it undoes (the model's `revert`), never by a machine on its own.
//!
//! The record of these three commands is the package name; the argument names are the same for every backend
//! ([`ARG_VERSION`], [`ARG_DIGEST`], [`ARG_SOURCE`]). An argument given twice is refused. `package.restore` refuses every
//! other argument (absent `version` takes files away, so a misspelling is never read as "none") and goes back only to
//! what the backend itself replaced at its last switch for this package: any other version, or "none" after an update,
//! is refused - the way back is no door for a downgrade.
//!
//! Name and version in a command are the ones of the vouched description that named this hash; the module that sends
//! the command takes all three from the same description (the proof binds the bytes, not the name).

use crate::module::{Applied, Value};

use super::{Keyed, Reply, Stamped};

/// Argument of `package.install`, `package.update` and `package.restore`: the version, as `software::Version` writes it.
/// In `package.restore` it is the version that was active before; absent = there was none.
pub const ARG_VERSION: &str = "version";
/// Argument of `package.install` and `package.update`: the SHA-256 of the checked file, the name it waits under in the stage.
pub const ARG_DIGEST: &str = "digest";
/// Argument of `package.install` and `package.update` (optional): where the file came from, kept in the list of files.
pub const ARG_SOURCE: &str = "source";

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
