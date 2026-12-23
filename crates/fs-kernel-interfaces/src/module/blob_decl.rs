//! What a command declares about the bytes a caller serves WITH it (`invokeWithBlob`): a ceiling of its own.
//!
//! Pattern: Value Object - [`BlobDecl`] is a checked pair (most bytes, longest time) that is never zero; [`DoorBlobLimits`] is the
//! door-wide pair the door itself holds (data of the door, never of a module). The object answers what holds
//! ([`BlobDecl::effective`]) and whether a door may take it ([`BlobDecl::within`]); the caller compares nothing.

use std::time::Duration;

use fs_kernel_storage::ByteCount;

use super::declaration::incomplete;
use super::{CommandFacts, Declaration, Refusal, kinds};
use crate::object::CheckedName as _;

/// The door-wide ceiling of the bytes served with a command: what every command without a declaration of its own gets, and what
/// no declaration may exceed (the door floor).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DoorBlobLimits {
    max_bytes: ByteCount,
    deadline: Duration,
}

impl DoorBlobLimits {
    /// The door-wide ceiling: at most `max_bytes`, read within `deadline`.
    #[must_use]
    pub fn new(max_bytes: ByteCount, deadline: Duration) -> Self {
        Self {
            max_bytes,
            deadline,
        }
    }

    /// The most bytes the door takes.
    #[must_use]
    pub fn max_bytes(&self) -> ByteCount {
        self.max_bytes
    }

    /// The longest time the door waits for them.
    #[must_use]
    pub fn deadline(&self) -> Duration {
        self.deadline
    }
}

/// Pattern: Value Object - the ceiling ONE command declares for its bytes (`blob = { max_bytes, deadline }`); never zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlobDecl {
    max_bytes: ByteCount,
    deadline: Duration,
}

impl BlobDecl {
    /// A declared ceiling of `max_bytes` within `deadline`.
    ///
    /// # Errors
    /// `bad-arguments`: zero bytes or a zero duration (a command that declares a blob and takes none).
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn new(max_bytes: ByteCount, deadline: Duration) -> Result<Self, Refusal> {
        if max_bytes.get() == 0 || deadline.is_zero() {
            return Err(Refusal::saying(
                &kinds::BAD_ARGUMENTS,
                "a blob declaration with zero bytes or a zero deadline",
            ));
        }
        Ok(Self {
            max_bytes,
            deadline,
        })
    }

    /// The declared most bytes.
    #[must_use]
    pub fn max_bytes(&self) -> ByteCount {
        self.max_bytes
    }

    /// The declared longest time.
    #[must_use]
    pub fn deadline(&self) -> Duration {
        self.deadline
    }

    /// What holds at `door`: the lower of each pair, never above the door floor.
    #[must_use]
    pub fn effective(&self, door: &DoorBlobLimits) -> (ByteCount, Duration) {
        (
            self.max_bytes.min(door.max_bytes()),
            self.deadline.min(door.deadline()),
        )
    }

    /// This declaration, if `door` can keep it.
    ///
    /// # Errors
    /// `bad-arguments`: more bytes or a longer time than the door-wide ceiling (refused as a whole, never clamped).
    #[allow(clippy::result_large_err)]
    pub fn within(self, door: &DoorBlobLimits) -> Result<Self, Refusal> {
        if self.max_bytes > door.max_bytes() || self.deadline > door.deadline() {
            return Err(Refusal::saying(
                &kinds::BAD_ARGUMENTS,
                "a blob declaration above the door-wide ceiling",
            ));
        }
        Ok(self)
    }
}

impl CommandFacts {
    /// The same command, with a ceiling of its own for the bytes served with it.
    #[must_use]
    pub fn with_blob(mut self, blob: BlobDecl) -> Self {
        self.blob = Some(blob);
        self
    }

    /// The declared ceiling of the bytes served with this command; `None` = it declares none (the door-wide limits hold).
    #[must_use]
    pub fn blob(&self) -> Option<&BlobDecl> {
        self.blob.as_ref()
    }

    /// What holds for the bytes of this command at `door`: its own declaration cut at the door floor, or the door-wide limits.
    #[must_use]
    pub fn blob_limits(&self, door: &DoorBlobLimits) -> (ByteCount, Duration) {
        self.blob
            .as_ref()
            .map_or((door.max_bytes(), door.deadline()), |b| b.effective(door))
    }
}

impl Declaration {
    /// This declaration, if `door` can keep every blob ceiling in it.
    ///
    /// # Errors
    /// `bad-arguments`: a command declares more bytes or a longer time than the door-wide ceiling. Refused as a whole at
    /// sheet read, never clamped; a command without `blob` is not touched.
    #[allow(clippy::result_large_err)]
    pub fn within(self, door: &DoorBlobLimits) -> Result<Self, Refusal> {
        for facts in self.commands.values() {
            if facts.blob.is_some_and(|b| b.within(door).is_err()) {
                return Err(incomplete(
                    facts.key.as_str(),
                    "declares a blob above the door-wide ceiling",
                ));
            }
        }
        Ok(self)
    }
}
