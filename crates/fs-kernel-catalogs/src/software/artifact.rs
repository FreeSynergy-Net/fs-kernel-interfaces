//! Pattern: Value object – one built cell: its hash, its signature and every place it can be fetched from.

use fs_kernel_signing::{Digest, SignatureKind};

use super::Cell;

/// Id of a destination (`github-release`, `ghcr`, `app-store`, a community's own mirror). Equals the id of a
/// destination object in fs-release.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DestinationId(pub String);

/// Where one copy of an artifact stands. The questions callers have are answered HERE; nobody else matches on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorState {
    /// Can be fetched.
    Live,
    /// Handed in and waiting (a store with review).
    Pending,
    /// The destination refused it; it has to be handed in again.
    Rejected,
}

impl MirrorState {
    /// May the catalog offer this copy to readers? Only a live one.
    #[must_use]
    pub fn offered(self) -> bool {
        matches!(self, Self::Live)
    }

    /// Does this copy count as "there" for the plan, so the cell is not built or handed in again? Live and pending do.
    #[must_use]
    pub fn present(self) -> bool {
        matches!(self, Self::Live | Self::Pending)
    }
}

/// One copy of an artifact at a destination.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mirror {
    /// The destination.
    pub destination: DestinationId,
    /// The address the destination returned.
    pub url: String,
    /// Where it stands.
    pub state: MirrorState,
}

/// The signature of an artifact as a reader needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureRef {
    /// The kind (which also tells the reader how to check it).
    pub kind: SignatureKind,
    /// Address of the detached signature file; `None` for an embedded signature.
    pub url: Option<String>,
}

/// One cell that exists. All mirrors hold the SAME bytes (one hash); a destination that changes the bytes (a store
/// that re-signs) is a separate cell with its own packager, never a mirror.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    /// Which cell.
    pub cell: Cell,
    /// SHA-256 of the file as shipped (after an embedded signature).
    pub digest: Digest,
    /// Size of the file in bytes (what is downloaded).
    pub size: u64,
    /// Size on disk after installing, in bytes, when the file names it.
    pub installed_size: Option<u64>,
    /// The signature; `None` only while a target is still unsigned (shown as such, never hidden). A reader does not
    /// install such an artifact: without a signature there is no `Verified` (see `fs_kernel_signing::Verifier`).
    pub signature: Option<SignatureRef>,
    /// Every place it can be fetched from.
    pub mirrors: Vec<Mirror>,
}

impl Artifact {
    /// True when the plan must not build this cell again: at least one mirror is live or pending.
    #[must_use]
    pub fn present(&self) -> bool {
        self.mirrors.iter().any(|m| m.state.present())
    }
}
