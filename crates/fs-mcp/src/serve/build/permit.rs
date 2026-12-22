//! The permit profile of the build seat, read from data.
//!
//! Pattern: Value Object (a profile, CLAUDE.md 7a.11) – what the seat may do is listed in a file; code reads it and
//! never branches on a level. Nothing picks or changes its own profile: the composition hands it in.

use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The shipped profile `seat.ai.builder`.
const SHIPPED: &str = include_str!("../../../profiles/seat.ai.builder.toml");

/// Why a profile could not be read.
#[derive(Debug, PartialEq, Eq)]
pub struct PermitError(pub String);

impl std::fmt::Display for PermitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "permit profile: {}", self.0)
    }
}

impl std::error::Error for PermitError {}

/// What a seat with this profile may do.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Permit {
    /// The profile name.
    pub name: String,
    /// The tools it may call.
    pub tools: Vec<String>,
    /// The kinds of run it may ask for.
    pub what: Vec<String>,
    /// Only repos below this folder.
    pub repo_root: PathBuf,
    /// Seconds `build.result` waits at most.
    pub result_wait_seconds: u64,
    /// The cargo calls that are never a kind of run (the floor).
    pub denied_cargo: Vec<String>,
}

impl Permit {
    /// The shipped profile.
    ///
    /// # Errors
    /// Only if the shipped file is broken (a test reads it).
    pub fn builder() -> Result<Self, PermitError> {
        Self::parse(SHIPPED)
    }

    /// Read a profile from text.
    ///
    /// # Errors
    /// [`PermitError`] when it is not valid, or a kind of run is on the deny list (the floor wins).
    pub fn parse(text: &str) -> Result<Self, PermitError> {
        let permit: Self = toml::from_str(text).map_err(|e| PermitError(e.to_string()))?;
        if let Some(bad) = permit.what.iter().find(|w| permit.denied_cargo.contains(w)) {
            return Err(PermitError(format!(
                "`{bad}` is denied and cannot be a kind of run"
            )));
        }
        Ok(permit)
    }

    /// May the seat call this tool?
    #[must_use]
    pub fn allows_tool(&self, tool: &str) -> bool {
        self.tools.iter().any(|t| t == tool)
    }

    /// May the seat ask for this kind of run?
    #[must_use]
    pub fn allows_what(&self, what: &str) -> bool {
        self.what.iter().any(|w| w == what)
    }

    /// Is this repo below the allowed folder? Compared by path components, so `/srv/FreeSynergyX` is outside.
    #[must_use]
    pub fn allows_repo(&self, repo: &Path) -> bool {
        repo.is_absolute()
            && !repo
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
            && repo.starts_with(&self.repo_root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_profile_reads_and_denies_what_the_user_denies() {
        let p = Permit::builder().unwrap();
        assert!(p.allows_tool("build.run") && !p.allows_tool("build.pipes"));
        assert!(p.allows_what("check") && !p.allows_what("publish"));
        for denied in ["install", "publish", "login", "yank", "owner", "clean"] {
            assert!(p.denied_cargo.iter().any(|d| d == denied), "{denied}");
        }
    }

    #[test]
    fn a_denied_word_cannot_become_a_kind_of_run() {
        let text = "name=\"x\"\ntools=[]\nwhat=[\"clean\"]\nrepo_root=\"/a\"\nresult_wait_seconds=1\ndenied_cargo=[\"clean\"]\n";
        assert!(Permit::parse(text).is_err());
    }

    #[test]
    fn a_repo_must_lie_below_the_root_by_path_not_by_prefix() {
        // a root that is absolute on every system, so the rows also run on Windows
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        let mut p = Permit::builder().unwrap();
        p.repo_root.clone_from(&root);
        assert!(p.allows_repo(&root.join("fs-kernel-types")));
        let sibling = format!("{}X", root.display());
        assert!(!p.allows_repo(&Path::new(&sibling).join("a")));
        assert!(!p.allows_repo(&root.join("..").join("etc")));
        assert!(!p.allows_repo(Path::new("relative")));
    }
}
