//! The ONE place where a program becomes trusted: the kernel reads the files itself.
//!
//! Pattern: Specification (a fixed list of rules) as FUNCTIONS, not as trait methods. A [`TrustedProgram`] is minted here and nowhere
//! else (its constructor is crate-private), and the facts come from a walk of the real path, level by level, never from a method a
//! family could override: a family hands over DATA (the anchors of [`SystemAnchors`]), the rules and the reading are the kernel's.
//!
//! The rules, in this order: the path is absolute and climbs nowhere; it is not below a place that is never trusted (the temporary
//! and device places, a code floor); it lies below an anchor of the family; then the walk: NO link at any level, nobody but the owner
//! (and root) may write to the file or to a folder on its way, every level is owned by root (a system tool) or by root or this user
//! (a program of ours), and the file is a regular file. The facts of the checked file (device, inode) stay in the result.

use std::path::{Component, Path};

use crate::{PlaceRefusal, Places, ProgramOrigin, TrustedProgram};

/// Places that are never trusted, whatever a family says (a code floor): where others can put files, and the system's own virtual
/// folders.
const NEVER: &[&str] = &["/tmp", "/var/tmp", "/dev", "/proc", "/sys", "/run"];

/// Where programs of the SYSTEM may live (an ALLOW floor in code, per OS): a family's anchors are intersected with it, so a family that
/// names `/` or `/home` still proves nothing outside. Linux and Android; another system has no floor yet and so trusts nothing.
#[cfg(any(target_os = "linux", target_os = "android"))]
const SYSTEM_FLOOR: &[&str] = &["/usr", "/bin", "/sbin", "/opt"];
#[cfg(not(any(target_os = "linux", target_os = "android")))]
const SYSTEM_FLOOR: &[&str] = &[];

/// Where the TOOLS of the system may live (the same floor without `/opt`).
#[cfg(any(target_os = "linux", target_os = "android"))]
const TOOL_FLOOR: &[&str] = &["/usr", "/bin", "/sbin"];
#[cfg(not(any(target_os = "linux", target_os = "android")))]
const TOOL_FLOOR: &[&str] = &[];

/// The person's program folder, computed by the kernel from the euid by [`own_home`](crate::own_home) (nothing a family or the
/// environment can move); `None` when the user database cannot say, the process is root, or a level of the home is not plain.
fn person_programs_root() -> Option<std::path::PathBuf> {
    crate::own_home()
        .ok()?
        .programs()
        .ok()
        .map(|anchor| anchor.path().to_path_buf())
}

/// Names that are NEVER run elevated, whatever a family lists (a backstop of the code, not the control: the control is the family's
/// closed list): shells, interpreters and launchers that turn one prompt into any command.
const LAUNCHERS: &[&str] = &[
    "sh",
    "bash",
    "dash",
    "zsh",
    "ksh",
    "csh",
    "tcsh",
    "fish",
    "ash",
    "env",
    "perl",
    "ruby",
    "node",
    "lua",
    "busybox",
    "sudo",
    "su",
    "doas",
    "pkexec",
    "nice",
    "nohup",
    "timeout",
    "xargs",
    "setsid",
    "chroot",
    "unshare",
    "nsenter",
    "flock",
    "awk",
    "gawk",
    "find",
    "tclsh",
    "wish",
    "expect",
    "runuser",
    "setpriv",
    "capsh",
    "stdbuf",
    "ionice",
    "taskset",
    "chrt",
    "script",
    "watch",
    "make",
    "pwsh",
    "systemd-run",
    "run0",
    "strace",
    "gdb",
];

/// Interpreter families: every name that STARTS with one of these words is a launcher (`perl5.36`, `ruby3.2`, `lua5.4`, `nodejs`,
/// `php8.2`, `python3.12`).
const LAUNCHER_PREFIXES: &[&str] = &["perl", "ruby", "lua", "node", "php", "python"];

/// Whether the file name is a shell, an interpreter or a launcher (`python3.12` is one: every name that starts with `python`).
fn is_launcher(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_none_or(|name| {
            LAUNCHER_PREFIXES
                .iter()
                .any(|prefix| name.starts_with(prefix))
                || LAUNCHERS.contains(&name)
        })
}

/// Which owners a level of the walk may have.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owners {
    /// Root only (the system's tools).
    RootOnly,
    /// Root or the user this process runs as (programs of ours, installed by the system or by the person).
    RootOrThisUser,
}

/// Proves `path` to be a program of ours that may be started or elevated.
///
/// # Errors
/// The first rule that does not hold, as a [`PlaceRefusal`].
pub fn trust_program(places: &dyn Places, path: &Path) -> Result<TrustedProgram, PlaceRefusal> {
    let anchors = places.system().runnable();
    let person = person_programs_root();
    let floor = Floor {
        system: SYSTEM_FLOOR,
        person: person.as_deref(),
    };
    prove(
        path,
        &anchors,
        &floor,
        None,
        Owners::RootOrThisUser,
        ProgramOrigin::Ours,
    )
}

/// Proves `path` to be the binary an installed package DECLARED for one of its own programs (the install path calls this after it verified the
/// signed package; the path comes from the package as installed, never from a peer or its argv). The walk is the one of [`trust_program`]; the
/// result keeps the file's identity (device, inode), which the door compares with `/proc/<pid>/exe` of a peer that claims to be this program.
///
/// # Errors
/// The first rule that does not hold, as a [`PlaceRefusal`].
pub fn declare_binary(
    places: &dyn Places,
    path: &Path,
) -> Result<crate::DeclaredBinary, PlaceRefusal> {
    let program = trust_program(places, path)?;
    let identity = program.identity().ok_or(PlaceRefusal::Unreadable)?;
    Ok(crate::DeclaredBinary::new(path.to_path_buf(), identity))
}

/// The program to START for a binary an installed package declared: ONE proof, no second walk. Path and identity are those of
/// [`declare_binary`], so the file the starter opens is compared with the file that was proved (device, inode) and there is no window
/// between two proofs of the same path. Origin `Ours`; never a system tool.
#[must_use]
pub fn trust_declared(declared: &crate::DeclaredBinary) -> TrustedProgram {
    TrustedProgram::new(
        declared.path().to_path_buf(),
        ProgramOrigin::Ours,
        Some(declared.identity()),
    )
}

/// Proves `path` to be a tool of the SYSTEM that may be elevated (never started as a person's program): ON the family's closed list
/// of elevatable tools (`SystemAnchors::elevatable`, exact paths; a tool that is not listed is refused however harmless its name), not
/// a shell, interpreter or launcher by name (even when listed), below a tools place of the family, every level owned by root.
///
/// # Errors
/// The first rule that does not hold, as a [`PlaceRefusal`].
pub fn trust_system_tool(places: &dyn Places, path: &Path) -> Result<TrustedProgram, PlaceRefusal> {
    let anchors: Vec<&crate::Anchor> = places.system().tools.iter().collect();
    let floor = Floor {
        system: TOOL_FLOOR,
        person: None,
    };
    prove(
        path,
        &anchors,
        &floor,
        Some(places.system().elevatable.as_slice()),
        Owners::RootOnly,
        ProgramOrigin::SystemTool,
    )
}

/// The ALLOW floor of one proof: the system places and, for a program of ours, the one program folder of the person.
struct Floor<'a> {
    system: &'a [&'a str],
    person: Option<&'a Path>,
}

impl Floor<'_> {
    fn holds(&self, path: &Path) -> bool {
        self.system.iter().any(|root| path.starts_with(root))
            || self.person.is_some_and(|root| path.starts_with(root))
    }
}

fn prove(
    path: &Path,
    anchors: &[&crate::Anchor],
    floor: &Floor<'_>,
    listed: Option<&[std::path::PathBuf]>,
    owners: Owners,
    origin: ProgramOrigin,
) -> Result<TrustedProgram, PlaceRefusal> {
    if !path.is_absolute() {
        return Err(PlaceRefusal::NotAbsolute);
    }
    if path
        .components()
        .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return Err(PlaceRefusal::Outside);
    }
    if NEVER.iter().any(|never| path.starts_with(never)) {
        return Err(PlaceRefusal::Outside);
    }
    // Both must hold: the family's anchors AND the floor of the kernel (a family cannot widen it).
    if !floor.holds(path) || !anchors.iter().any(|anchor| anchor.holds(path)) {
        return Err(PlaceRefusal::Outside);
    }
    // Elevation: the CONTROL is the family's closed list of exact paths; the name floor and the identity floor are the backstop behind it.
    if let Some(list) = listed {
        if is_launcher(path) {
            return Err(PlaceRefusal::Launcher);
        }
        if !list.iter().any(|entry| entry == path) {
            return Err(PlaceRefusal::NotListed);
        }
    }
    let identity = walk::check(path, owners == Owners::RootOnly, Path::new("/"))?;
    if listed.is_some() && walk::is_launcher_file(identity) {
        return Err(PlaceRefusal::Launcher);
    }
    Ok(TrustedProgram::new(
        path.to_path_buf(),
        origin,
        Some(identity),
    ))
}

#[cfg(unix)]
mod walk;

/// Where this system has no reader of the facts yet, nothing is trusted (fail closed). The Windows reader is a card.
#[cfg(not(unix))]
mod walk {
    use std::path::Path;

    use crate::{FileIdentity, PlaceRefusal};

    pub(super) fn check(_: &Path, _: bool, _: &Path) -> Result<FileIdentity, PlaceRefusal> {
        Err(PlaceRefusal::Unreadable)
    }

    pub(super) fn is_launcher_file(_: FileIdentity) -> bool {
        true
    }
}

#[cfg(all(test, unix))]
mod identity_tests;

#[cfg(test)]
mod floor_tests;
