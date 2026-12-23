//! Pattern: Value object – one square of the table package × version × target; the unit the workflow builds and resumes by.

use fs_kernel_os::PackageName;

use super::{Declaration, Release, TargetId};

/// One wanted artifact. A cell is done when the catalog has an [`Artifact`](super::Artifact) for it; a run that stops
/// half way loses nothing, the next run sees the same missing cells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// The package.
    pub package: PackageName,
    /// The version.
    pub version: Release,
    /// The target.
    pub target: TargetId,
}

impl Declaration {
    /// The cells this declaration wants: one per target, at the declared version.
    #[must_use]
    pub fn cells(&self) -> Vec<Cell> {
        self.targets
            .iter()
            .map(|t| Cell {
                package: self.package.clone(),
                version: self.version.clone(),
                target: t.clone(),
            })
            .collect()
    }
}

impl std::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}@{}@{}",
            self.package.as_str(),
            self.version,
            self.target
        )
    }
}
