//! Pattern: Value Object - what a confinement is asked to allow. Data, with floors in code: a plan that breaks a floor is refused.

use std::fmt;
use std::path::{Component, Path, PathBuf};

use crate::DeviceRights;

/// Why a confinement was not made.
#[derive(Debug, PartialEq, Eq)]
pub enum ConfinementRefused {
    /// The plan breaks a floor (a path that must never be allowed).
    Floor(PathBuf),
    /// The system gives less than the plan's minimum.
    Below {
        /// The level the plan asks for.
        wanted: u8,
        /// The level the system gives.
        got: u8,
    },
    /// The memory the plan allows is nothing or more than the floor.
    Memory(u64),
    /// The plan gives a device more than read, write and ioctl (the right named).
    Rights(&'static str),
    /// The process has other threads than the calling one, which a confinement would leave out (thread count found).
    Threads(usize),
    /// The system refused the request.
    System(String),
}

impl fmt::Display for ConfinementRefused {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Floor(path) => write!(
                to,
                "the confinement plan allows {}, which no plan may",
                path.display()
            ),
            Self::Below { wanted, got } => write!(
                to,
                "the system confines at level {got}, the plan needs {wanted}"
            ),
            Self::Memory(bytes) => write!(
                to,
                "the confinement plan allows {bytes} bytes of memory, which no plan may"
            ),
            Self::Rights(right) => write!(
                to,
                "the confinement plan gives a device the right to {right}, which no plan may"
            ),
            Self::Threads(n) => write!(
                to,
                "{n} threads run; a confinement binds only the calling thread and those it makes later"
            ),
            Self::System(why) => write!(to, "the system refused the confinement: {why}"),
        }
    }
}

impl std::error::Error for ConfinementRefused {}

/// Floor: where people's own files live; a plan reads none of them and no folder above them (decided in code, never read from the
/// environment, which the host supplies).
const PRIVATE_ROOTS: [&str; 6] = [
    "/home",
    "/root",
    "/run/user",
    "/var/home",
    "/tmp",
    "/var/tmp",
];

/// Whether `path` is relative, holds a `.` or `..` (never normalised: refused), is `/`, is, holds or lies below a private root, or is a `/proc` path other than `/proc/self` and below.
fn forbidden(path: &Path) -> bool {
    let private = PRIVATE_ROOTS
        .iter()
        .map(Path::new)
        .any(|root| path.starts_with(root) || root.starts_with(path));
    let proc = path.starts_with("/proc") && !path.starts_with("/proc/self");
    let unclean = !path
        .components()
        .all(|part| matches!(part, Component::RootDir | Component::Normal(_)));
    !path.is_absolute()
        || path.to_str().is_none()
        || unclean
        || path == Path::new("/")
        || private
        || proc
}

/// Floor (deny, no profile lifts it): below `/dev`, these are never a device of a plan - memory and port access, input injection,
/// terminals, and the folders that hold FILES (tmpfs). A name that STARTS with one of the prefixes counts (`tty0`, `ttyS1`).
const DENIED_IN_DEV: [&str; 11] = [
    "mem",
    "kmem",
    "port",
    "uinput",
    "input",
    "tty",
    "pts",
    "ptmx",
    "shm",
    "mqueue",
    "hugepages",
];

/// Floor (allow-list): the only first names below `/dev` a plan may list, as exact names: the graphics render nodes, the NVIDIA nodes
/// (`nvidia0`, `nvidiactl`, `nvidia-uvm`) and `null`. A profile may list fewer, never other ones.
const ALLOWED_IN_DEV: [&str; 7] = [
    "dri",
    "null",
    "nvidiactl",
    "nvidia-uvm",
    "nvidia-uvm-tools",
    "nvidia-modeset",
    "nvidia-caps",
];

/// Whether the first name below `/dev` is on the allow-list: an EXACT name (so `nullb0`, a block device, is not `null`), or `nvidia`
/// followed by digits only (`nvidia0`, `nvidia1`).
fn allowed_name(first: &str) -> bool {
    ALLOWED_IN_DEV.contains(&first)
        || first
            .strip_prefix("nvidia")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether `path` is a device path a plan may list: a clean absolute path below `/dev` (no `.` or `..`), whose first name is on the
/// allow-list and not on the deny floor. (The adapter checks again after canonicalize that it is a char device.)
fn device_ok(path: &Path) -> bool {
    let Ok(below) = path.strip_prefix("/dev") else {
        return false;
    };
    let mut names = below.components();
    let Some(Component::Normal(first)) = names.next() else {
        return false;
    };
    let first = first.to_string_lossy();
    path.is_absolute()
        && names.all(|part| matches!(part, Component::Normal(_)))
        && !DENIED_IN_DEV.iter().any(|bad| first.starts_with(bad))
        && allowed_name(&first)
}

/// Bytes in a gibibyte.
const GIB: u64 = 1 << 30;
/// Floor: no plan may allow more memory than this (stricter yes, weaker never).
pub(crate) const MOST_MEMORY: u64 = 16 * GIB;

/// What the engine process may reach. Everything else is closed to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfinementPlan {
    /// Read-only: the runner's own files, system libraries and graphics drivers.
    pub read: Vec<PathBuf>,
    /// Read and write: only device nodes (the graphics device), never a directory of files.
    pub devices: Vec<PathBuf>,
    /// The lowest confinement level (the system's own number) the plan accepts; below it the start is refused. `None` = best
    /// effort, said out loud in the report (a stricter profile asks for a number, never a weaker one).
    pub minimum: Option<u8>,
    /// What the plan wanted but a floor forbids (said in the report, never silently dropped).
    pub left_out: Vec<PathBuf>,
    /// The most memory (bytes of data segment and private writable mappings) the process may hold, set before the engine starts.
    /// Not the whole address space: graphics drivers reserve large virtual ranges.
    pub memory: u64,
    /// What the process may do with a device: only the least rights (read, write, ioctl); a wider right is refused by [`Self::check`].
    pub device_rights: DeviceRights,
}

impl ConfinementPlan {
    /// What a graphics engine needs on a Linux system: these paths are data and may be changed by a profile; the floors are not.
    #[must_use]
    pub fn standard(own_folder: &Path) -> Self {
        let read = [
            "/usr",
            "/lib",
            "/lib64",
            "/etc/ld.so.cache",
            "/etc/ld.so.conf",
            "/etc/ld.so.conf.d",
            "/etc/vulkan",
            "/etc/glvnd",
            "/etc/os-release",
            "/sys/devices",
            "/sys/class/drm",
            "/proc/self",
        ];
        let (own, left_out) = if forbidden(own_folder) {
            (None, vec![own_folder.to_path_buf()])
        } else {
            (Some(own_folder.to_path_buf()), Vec::new())
        };
        Self {
            read: read.iter().map(PathBuf::from).chain(own).collect(),
            devices: ["/dev/dri", "/dev/null"]
                .iter()
                .map(PathBuf::from)
                .collect(),
            minimum: None,
            left_out,
            memory: 6 * GIB,
            device_rights: DeviceRights::least(),
        }
    }

    /// The floors: no path is relative, `/` and the private roots (`/home`, `/root`, `/run/user`, `/var/home`, `/tmp`, `/var/tmp`,
    /// and every folder above them) are never read, `/proc` only as `/proc/self`, a device is on the allow-list below `/dev` (`dri`, `nvidia*`, `null`) and never on the deny floor (`mem`, `kmem`, `port`, `uinput`, `input`, `tty*`, `pts`, `ptmx`, `shm`, `mqueue`, `hugepages`).
    ///
    /// # Errors
    /// [`ConfinementRefused::Floor`] naming the first path that breaks one.
    pub fn check(&self) -> Result<(), ConfinementRefused> {
        for path in &self.read {
            if forbidden(path) {
                return Err(ConfinementRefused::Floor(path.clone()));
            }
        }
        self.device_rights.check()?;
        if self.memory == 0 || self.memory > MOST_MEMORY {
            return Err(ConfinementRefused::Memory(self.memory));
        }
        for path in &self.devices {
            if !device_ok(path) {
                return Err(ConfinementRefused::Floor(path.clone()));
            }
        }
        Ok(())
    }

    /// Whether `got` (the system's level, `None` = nothing) meets the minimum the plan asks for.
    ///
    /// # Errors
    /// [`ConfinementRefused::Below`].
    pub fn minimum_met(&self, got: Option<u8>) -> Result<(), ConfinementRefused> {
        match self.minimum {
            Some(wanted) if got.unwrap_or(0) < wanted => Err(ConfinementRefused::Below {
                wanted,
                got: got.unwrap_or(0),
            }),
            _ => Ok(()),
        }
    }
}
