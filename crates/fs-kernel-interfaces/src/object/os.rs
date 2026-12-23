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
//!   backend asks the stage for it (the stage guarantees the bytes match the proof) and refuses when nothing waits there;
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
//! Several packages in ONE run ([`ARG_TRANSACTION`], pattern: Unit of Work). A command still names one file; what belongs
//! together is collected and applied once, so the system is asked once and the person confirms once:
//! - `package.install` / `package.update` with the argument `transaction` are checked exactly like without it (name,
//!   version, the stage, the proof, the bytes) and then only NOTED under that name. Nothing on the system changes;
//! - a transaction belongs to the living CONNECTION that noted its first item - not to the sender alone: every program
//!   of one person is the same sender. Only that connection notes more under the name and commits it; from any other
//!   connection both are refused and nothing is noted. The transaction ends with its connection (and with the backend
//!   object); what was never committed changes nothing. Run and profile follow from the connection. The connection
//!   is the one of the command's sender (`Stamped::who`, `Context::link`): the backend keeps that mark with the
//!   transaction, asks `ConnectionMark::same` for every further note and for the commit, and drops what `ConnectionMark::living` denies.
//!   It also keeps person and actor of the first note and refuses any other. A sender whose context is tied to no
//!   connection gets no transaction: both commands are refused. No argument and no method names a connection;
//! - one package once: a second note for the same record under the same name is refused;
//! - `package.commit` (record = the transaction name, no argument) applies everything noted under it in one run. A
//!   note is no clearance for good: at the commit every item is checked AGAIN as a single command would be at that
//!   moment (still staged and not withdrawn, the proof, the bytes, the file is the named package and version, the
//!   system state it starts from), and after the run every package must be at its version. A withdrawn file is the
//!   cancel of the whole transaction. A commit uses the name up, whatever its answer - from the moment its connection
//!   takes the noted items. A command that does not pass the door (an unknown or doubled argument, a bad name) is no
//!   commit and changes nothing;
//! - all or nothing, honestly: not every system has a real transaction. A backend that had to switch one by one puts
//!   back what it switched. If it cannot, the answer is `failed` and names for every package where it stands - never
//!   `installed` - and the way-back fact of each package says the truth;
//! - after a commit every package has its own way back (`package.restore`), as if it had been installed alone;
//! - who may send is asked per command as always: a package that the sender may not install is never noted, so a
//!   commit cannot carry anything past the rules. A backend bounds how many packages one transaction holds, how many
//!   are open and how long, and refuses beyond that.
//!
//! The transaction name is made by the sender: 1 to 64 of `a-z 0-9 -`, never part of a path.
//!
//! "Is it running?" is ONE question to the backend that has the package: `package.running` (record = the package name,
//! no argument). The backend knows which files are the package's and asks the process list of its platform; it answers
//! `yes`, `no` or `unknown` in the text of the reply, and `unknown` counts as `yes`. A module sends it before an update
//! or a removal, under the lock of the package; it never asks a package manager or a process list itself, and no list
//! of files crosses the door for this. The command changes nothing. The answer is true only for its moment: a backend
//! whose platform cannot replace the files of a running program still refuses at the switch, the question does not
//! replace that.
//!
//! "What is there?" is ONE question too: `package.state` (record = the package name, no argument; changes nothing),
//! answered in the text of the reply by [`Presence`](super::Presence): `absent`, `present <version>` or `unknown`. A
//! module sends it before a first install, which only `absent` allows, and before an update, which only a `present`
//! version older than the new one allows; it asks again under the lock of the package right before the change. A
//! backend that does not serve the key counts as `unknown`.
//!
//! The version in a command ([`ARG_VERSION`]) is the text of `software::Release` of the contract `catalogs`: the
//! version as its publisher wrote it (`1.4.2`, `26.11_6`). A backend only COMPARES it, exactly - with what the file
//! says about itself and with its way-back fact. It never orders two versions, never reads meaning into the text and
//! never writes it into a command line; a backend that keeps files under the version refuses a text that is not one
//! safe part of a path. Which version is newer, and that an installed one is never lowered, is the sending module's
//! question (`VersionOrder`); two versions it cannot order are refused there.
//!
//! Name and version in a command are the ones of the vouched description that named this hash; the module that sends
//! the command takes all three from the same description (the proof binds the bytes, not the name).

use crate::module::{Applied, Value};

use super::{Keyed, Reply, Stamped};

/// The command key of the way back of a failed install or update (additive contract constant). It is `planned` on the
/// capability list and stays so: nothing here serves it yet.
pub const PACKAGE_RESTORE: &str = "package.restore";
/// Argument of `package.install`, `package.update` and `package.restore`: the version, the text of `software::Release`
/// (as its publisher wrote it; compared exactly, never ordered by a backend). In `package.restore` it is the version
/// that was active before; absent = there was none.
pub const ARG_VERSION: &str = "version";
/// Argument of `package.install` and `package.update`: the SHA-256 of the checked file, the name it waits under in the stage.
pub const ARG_DIGEST: &str = "digest";
/// Argument of `package.install` and `package.update` (optional): where the file came from, kept in the list of files.
pub const ARG_SOURCE: &str = "source";

/// Argument of `package.install` and `package.update` (optional): the name of the transaction the package is collected
/// under instead of being applied at once; `package.commit` with that name as its record applies them together.
pub const ARG_TRANSACTION: &str = "transaction";

/// Pattern: Value Object - what the machine is; read once at start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Host {
    /// The platform triplet (`x86_64-unknown-linux-gnu`).
    pub triplet: String,
    /// More facts by name (`os-release.id`, `os-release.id-like`, `package-manager`), as text. `os-release.id` is the
    /// `ID` of the os-release file and nothing else; `os-release.id-like` holds the words of `ID_LIKE`, separated by
    /// spaces. A backend that asks for a family (`debian`, `fedora`) reads both, so it also fits the systems derived
    /// from it.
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
