//! Pattern: Value object – what a package wants built. Data in the catalog, never logic in the workflow.

use fs_kernel_os::PackageName;

use super::{Release, TargetId};

/// The kind of work a package needs, by name: `compile` (modules, libs, tools) or `package-only` (programs, which are
/// descriptions without code). Equals the id of a work object in fs-release; a third kind is a new object there.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkId(pub String);

/// One package as the catalog declares it. Adding a target to `targets` is the WHOLE act of "we also ship this for
/// X": the next run of the workflow finds the missing cell and builds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    /// The package.
    pub package: PackageName,
    /// The repository it is built from (`FreeSynergy-Net/fs-tasks`).
    pub repo: String,
    /// The released version that is wanted (the tag without `v`). Only a new version here makes new cells; a change of
    /// texts, icons or mirrors does not, so a catalog DATA update never triggers a build.
    pub version: Release,
    /// The kind of work.
    pub work: WorkId,
    /// The wanted targets.
    pub targets: Vec<TargetId>,
    /// The module packages this package needs at run time. A target with link mode "separate" ships them as their own
    /// cells; a target with link mode "bundled" (iOS) packs them into this package's cell.
    pub modules: Vec<PackageName>,
}
