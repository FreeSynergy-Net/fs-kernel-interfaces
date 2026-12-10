//! Pattern: Port (ports and adapters) – checked bytes wait in a stage; the object that uses them (an OS backend that
//! installs) asks for them by their hash. A command stays text: it names the hash, never the bytes and never the proof.
//!
//! Why a stage: a command of the object model carries text only. The bytes of a package cannot travel in it, and the
//! proof [`Verified`] must not (a proof rebuilt from text proves nothing). So the module that had the file checked
//! puts bytes and proof here, sends the command with the hash, and takes them out again afterwards.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::{Digest, Verified};

/// Bytes with the proof that they were checked, waiting to be used once.
///
/// The object holds the rule itself (tell, don't ask): a `Staged` exists only when the SHA-256 of its bytes IS the
/// hash of its proof, checked in [`Staged::new`]. The bytes are owned and never change afterwards, so the user works
/// from this one buffer and has nothing left to measure (no path is read again). A stage that was handed bytes of
/// another file, or of a file swapped after the check, cannot be built.
pub struct Staged {
    verified: Verified,
    bytes: Vec<u8>,
    withdrawn: AtomicBool,
}

/// The proof and the LENGTH only: a `{:?}` in an error path never writes a package into a log.
impl fmt::Debug for Staged {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Staged")
            .field("verified", &self.verified)
            .field("bytes", &self.bytes.len())
            .field("withdrawn", &self.withdrawn())
            .finish()
    }
}

/// Why bytes were not staged: they are not the bytes the proof was made for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unmatched {
    /// The hash the proof stands for.
    pub proved: Digest,
    /// The hash of the bytes that were offered.
    pub offered: Digest,
}

impl fmt::Display for Unmatched {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the bytes are not the proved ones: proof {}, bytes {}",
            self.proved, self.offered
        )
    }
}

impl std::error::Error for Unmatched {}

impl Staged {
    /// The bytes with their proof, only when they are the proved bytes. Needs the feature `measure` (the one place
    /// a hash is made); a build without it can read a stage but never fill one.
    ///
    /// # Errors
    /// [`Unmatched`] when the SHA-256 of `bytes` is not [`Verified::digest`].
    #[cfg(feature = "measure")]
    pub fn new(verified: Verified, bytes: Vec<u8>) -> Result<Self, Unmatched> {
        let offered = Digest::of(&bytes);
        if &offered != verified.digest() {
            return Err(Unmatched {
                proved: verified.digest().clone(),
                offered,
            });
        }
        Ok(Self {
            verified,
            bytes,
            withdrawn: AtomicBool::new(false),
        })
    }

    /// The proof. Its hash is the key under which the stage hands this out.
    #[must_use]
    pub fn verified(&self) -> &Verified {
        &self.verified
    }

    /// The bytes; they are the proved ones (checked when the stage was made). A backend that writes them to disk writes
    /// to a fresh private directory only the installing user can write (or hands over an fd), never to a shared or
    /// world-writable path: the OS tool reads the file later.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Takes the offer back: the person cancelled, or the module gave up. It cannot be undone.
    pub fn withdraw(&self) {
        self.withdrawn.store(true, Ordering::SeqCst);
    }

    /// True once the offer was taken back. Whoever is working with the bytes asks between its steps (before each
    /// file it writes) and then stops and leaves everything as it was before it began.
    #[must_use]
    pub fn withdrawn(&self) -> bool {
        self.withdrawn.load(Ordering::SeqCst)
    }
}

/// Pattern: Port - Where checked bytes wait. One object per module that installs; it is handed to each object that may use the
/// bytes when that object is built.
///
/// Duties of an implementation: it hands out only what was put in as a [`Staged`], under the hash of its proof
/// and nothing else; it keeps a bound on what waits (count and bytes); what was taken out by the module is gone.
pub trait Stage: Send + Sync {
    /// What waits under `digest`; `None` when nothing does. The answer for an unknown hash is the same whether
    /// something else waits or not.
    fn staged(&self, digest: &Digest) -> Option<Arc<Staged>>;
}
