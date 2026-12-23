//! Pattern: Conformance suite - the rows every backend that serves `package.state` runs.

use crate::object::{OsBackend, Stamped};

use fs_kernel_os::{PACKAGE_STATE, Presence};

/// What the backend under test is asked. Each command is `package.state` for one record.
#[derive(Debug)]
#[non_exhaustive]
pub struct StateCase<'a> {
    /// About a name the system has nothing under.
    pub absent: &'a Stamped,
    /// About a name installed in `version`.
    pub installed: &'a Stamped,
    /// That version.
    pub version: &'a str,
    /// The installed name again, with an argument added.
    pub argued: &'a Stamped,
}

impl<'a> StateCase<'a> {
    /// The case.
    #[must_use]
    pub fn new(
        absent: &'a Stamped,
        installed: &'a Stamped,
        version: &'a str,
        argued: &'a Stamped,
    ) -> Self {
        Self {
            absent,
            installed,
            version,
            argued,
        }
    }
}

/// The broken rows; empty means conformant.
pub async fn check_package_state(
    backend: &dyn OsBackend,
    case: StateCase<'_>,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if !backend.serves(PACKAGE_STATE) {
        broken.push("PS1 the backend says it serves package.state");
    }
    let absent = backend.run(case.absent).await;
    if absent.ok().map(|a| Presence::from_text(&a.text)) != Some(Presence::Absent) {
        broken.push("PS2 a name the system has nothing under is absent");
    }
    let there = backend.run(case.installed).await;
    if there.ok().map(|a| Presence::from_text(&a.text)) != Some(Presence::present(case.version)) {
        broken.push("PS3 an installed name is present with exactly its version");
    }
    if backend.run(case.argued).await.is_ok() {
        broken.push("PS4 an argument is refused");
    }
    broken
}

/// For a system that cannot be asked (its program fails): the one row PS5.
pub async fn check_state_unaskable(backend: &dyn OsBackend, about: &Stamped) -> Vec<&'static str> {
    match backend.run(about).await {
        Ok(reply) if Presence::from_text(&reply.text) != Presence::Unknown => {
            vec!["PS5 a system that cannot be asked is never absent or present"]
        }
        _ => Vec::new(),
    }
}
