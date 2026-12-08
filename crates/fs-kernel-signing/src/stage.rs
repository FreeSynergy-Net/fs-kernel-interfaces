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
/// Who makes one: only the code that has just received this [`Verified`] from a [`Verifier`](crate::Verifier) for
/// these very bytes. A reviewer says NO to any other maker. This crate measures nothing, so the USER of a `Staged`
/// measures [`Staged::bytes`] against [`Verified::digest`] before the first byte is acted on, and works from that
/// same buffer (no path is read again).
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

impl Staged {
    /// The bytes with their proof.
    #[must_use]
    pub fn new(verified: Verified, bytes: Vec<u8>) -> Self {
        Self {
            verified,
            bytes,
            withdrawn: AtomicBool::new(false),
        }
    }

    /// The proof. Its hash is the key under which the stage hands this out.
    #[must_use]
    pub fn verified(&self) -> &Verified {
        &self.verified
    }

    /// The bytes; to be measured by whoever uses them.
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
