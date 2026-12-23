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

/// The ONE folder of a person's own programs, below the home the user database names (never `$HOME`, never the overridable
/// `Places::person`): `<home>/.local/share/freesynergy/programs`.
#[cfg(any(unix, test))]
const PERSON_PROGRAMS: &str = ".local/share/freesynergy/programs";

/// The home of user `uid` in the text of a passwd file (`name:x:uid:gid:gecos:home:shell`); the first entry wins, as in the system.
#[cfg(any(unix, test))]
fn passwd_home(passwd: &str, uid: u32) -> Option<std::path::PathBuf> {
    let want = uid.to_string();
    passwd.lines().find_map(|line| {
        let mut f = line.split(':');
        let name = f.next()?;
        if name.is_empty() || name.starts_with('#') || f.nth(1)? != want {
            return None;
        }
        let home = std::path::PathBuf::from(f.nth(2)?);
        home.is_absolute().then_some(home)
    })
}

/// The person's program folder, computed by the kernel from the uid (nothing a family or the environment can move); `None` when the
/// user database cannot say.
#[cfg(unix)]
fn person_programs_root() -> Option<std::path::PathBuf> {
    let uid = rustix::process::geteuid().as_raw();
    let passwd = std::fs::read_to_string("/etc/passwd").ok()?;
    Some(passwd_home(&passwd, uid)?.join(PERSON_PROGRAMS))
}
#[cfg(not(unix))]
fn person_programs_root() -> Option<std::path::PathBuf> {
    None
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
mod walk {
    use std::fs;
    use std::os::unix::fs::MetadataExt as _;
    use std::path::Path;

    use crate::{FileIdentity, PlaceRefusal};

    /// Reads every level of `path` from the root (`lstat`, no link followed) and refuses the first level that breaks a rule.
    /// `from` is the first level that is read (the root in production; a test starts below a folder it owns).
    pub(super) fn check(
        path: &Path,
        root_only: bool,
        from: &Path,
    ) -> Result<FileIdentity, PlaceRefusal> {
        let me = rustix::process::geteuid().as_raw();
        let mut level = std::path::PathBuf::new();
        let mut last = None;
        for part in path.components() {
            level.push(part);
            if !level.starts_with(from) {
                continue;
            }
            let meta = fs::symlink_metadata(&level).map_err(|_| PlaceRefusal::Unreadable)?;
            if meta.file_type().is_symlink() {
                return Err(PlaceRefusal::LinkOnTheWay);
            }
            if meta.mode() & 0o022 != 0 {
                return Err(PlaceRefusal::WritableByOthers);
            }
            let owner = meta.uid();
            let fine = owner == 0 || (!root_only && owner == me);
            if !fine {
                return Err(if root_only {
                    PlaceRefusal::NotOwnedByRoot
                } else {
                    PlaceRefusal::NotOwnedByUs
                });
            }
            last = Some(meta);
        }
        let meta = last.ok_or(PlaceRefusal::Unreadable)?;
        if !meta.is_file() {
            return Err(PlaceRefusal::Unreadable);
        }
        Ok(FileIdentity {
            device: meta.dev(),
            inode: meta.ino(),
        })
    }

    /// LIMIT (card N8, documented): only the five folders of `FOLDERS` are searched for launchers by identity; a launcher that lives
    /// elsewhere, or a listed path outside those folders, is caught by the NAME floor and the closed list, not by identity.
    ///
    /// Whether the checked file IS one of the well-known launchers by identity (device and inode): a renamed one or a hard link to
    /// `sh`, `env`, `python3` ... is the same file under another name. The launchers are looked up by name in the standard folders.
    pub(super) fn is_launcher_file(identity: FileIdentity) -> bool {
        const FOLDERS: &[&str] = &["/usr/bin", "/bin", "/usr/sbin", "/sbin", "/usr/local/bin"];
        super::LAUNCHERS
            .iter()
            .chain(&["python3", "python"])
            .any(|name| {
                FOLDERS.iter().any(|folder| {
                    fs::metadata(std::path::Path::new(folder).join(name)).is_ok_and(|meta| {
                        meta.dev() == identity.device && meta.ino() == identity.inode
                    })
                })
            })
    }
}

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
mod identity_tests {
    use std::os::unix::fs::MetadataExt as _;

    use crate::FileIdentity;

    #[test]
    fn a_file_with_the_identity_of_sh_is_a_launcher_under_any_name() {
        let sh = std::fs::metadata("/usr/bin/sh").expect("a shell");
        let same = FileIdentity {
            device: sh.dev(),
            inode: sh.ino(),
        };
        assert!(super::walk::is_launcher_file(same));
        let true_ = std::fs::metadata("/usr/bin/true").expect("true");
        let other = FileIdentity {
            device: true_.dev(),
            inode: true_.ino(),
        };
        assert!(
            !super::walk::is_launcher_file(other),
            "an ordinary tool is no launcher"
        );
    }
}

#[cfg(test)]
mod floor_tests {
    use std::path::Path;

    use super::{Floor, SYSTEM_FLOOR, passwd_home};

    #[test]
    fn the_floor_holds_only_the_system_places_and_the_one_person_folder() {
        let person = Path::new("/home/anna/.local/share/freesynergy/programs");
        let floor = Floor {
            system: SYSTEM_FLOOR,
            person: Some(person),
        };
        if cfg!(any(target_os = "linux", target_os = "android")) {
            assert!(floor.holds(Path::new("/usr/bin/true")));
            assert!(floor.holds(Path::new("/opt/fs/starter/x")));
        }
        assert!(floor.holds(&person.join("tool")));
        // a user-owned 0755 file anywhere else in the home is no program of ours
        assert!(!floor.holds(Path::new("/home/anna/Downloads/x")));
        assert!(!floor.holds(Path::new("/home/anna/.local/share/freesynergy/other/x")));
        assert!(!floor.holds(Path::new("/home/anna")));
    }

    #[test]
    fn the_home_comes_from_the_user_database_by_uid() {
        let passwd = "root:x:0:0:root:/root:/bin/sh\nanna:x:1000:1000:Anna:/home/anna:/bin/bash\nanna2:x:1000:1000::/home/other:/bin/sh\n";
        assert_eq!(
            passwd_home(passwd, 1000),
            Some("/home/anna".into()),
            "the first entry wins"
        );
        assert_eq!(passwd_home(passwd, 4242), None);
        assert_eq!(
            passwd_home("anna:x:1000:1000::relative:/bin/sh\n", 1000),
            None,
            "a relative home is no home"
        );
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;
    use std::os::unix::fs::{PermissionsExt as _, symlink};

    use crate::{FileIdentity, PlaceRefusal};

    fn at(
        path: &std::path::Path,
        root_only: bool,
        from: &std::path::Path,
    ) -> Result<FileIdentity, PlaceRefusal> {
        super::walk::check(path, root_only, from)
    }

    fn tree() -> (tempfile::TempDir, std::path::PathBuf) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).expect("mode");
        let sub = dir.path().join("programs");
        fs::create_dir(&sub).expect("folder");
        fs::set_permissions(&sub, fs::Permissions::from_mode(0o755)).expect("mode");
        let program = sub.join("tool");
        fs::write(&program, b"#!/bin/sh\n").expect("file");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("mode");
        (dir, program)
    }

    #[test]
    fn a_plain_program_of_this_user_is_read_with_its_identity() {
        let (dir, program) = tree();
        let found = at(&program, false, dir.path()).expect("a plain program passes");
        let meta = fs::metadata(&program).expect("meta");
        assert_eq!(found.inode, std::os::unix::fs::MetadataExt::ino(&meta));
    }

    #[test]
    fn a_link_in_a_middle_folder_is_refused() {
        let (dir, program) = tree();
        let via = dir.path().join("via");
        symlink(program.parent().expect("parent"), &via).expect("link");
        assert_eq!(
            at(&via.join("tool"), false, dir.path()),
            Err(PlaceRefusal::LinkOnTheWay)
        );
    }

    #[test]
    fn a_link_as_the_file_is_refused() {
        let (dir, program) = tree();
        let link = dir.path().join("programs").join("alias");
        symlink(&program, &link).expect("link");
        assert_eq!(
            at(&link, false, dir.path()),
            Err(PlaceRefusal::LinkOnTheWay)
        );
    }

    #[test]
    fn a_file_or_folder_that_others_may_write_is_refused() {
        let (dir, program) = tree();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o775)).expect("mode");
        assert_eq!(
            at(&program, false, dir.path()),
            Err(PlaceRefusal::WritableByOthers)
        );
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("mode");
        fs::set_permissions(
            program.parent().expect("parent"),
            fs::Permissions::from_mode(0o757),
        )
        .expect("mode");
        assert_eq!(
            at(&program, false, dir.path()),
            Err(PlaceRefusal::WritableByOthers)
        );
    }

    #[test]
    fn a_system_tool_owned_by_this_user_is_not_root_owned() {
        let (dir, program) = tree();
        if rustix::process::geteuid().is_root() {
            return; // as root every file of the test is root's: the row needs a plain user
        }
        assert_eq!(
            at(&program, true, dir.path()),
            Err(PlaceRefusal::NotOwnedByRoot)
        );
    }

    #[test]
    fn a_folder_is_no_program() {
        let (dir, program) = tree();
        assert_eq!(
            at(program.parent().expect("parent"), false, dir.path()),
            Err(PlaceRefusal::Unreadable)
        );
    }

    #[test]
    fn the_real_system_tool_below_usr_bin_passes_from_the_root() {
        // A real file of any Linux: root's, no link on the way, not writable by others (usr-merged systems keep /usr/bin a folder).
        let found = at(
            std::path::Path::new("/usr/bin/true"),
            true,
            std::path::Path::new("/usr"),
        );
        assert!(found.is_ok(), "{found:?}");
    }
}
