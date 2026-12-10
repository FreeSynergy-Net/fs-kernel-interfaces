//! Pattern: Specification - "is this file not older than what was accepted, and still valid?", the claims check of
//! [`SourceTrust::check`](crate::SourceTrust::check) as ONE function. Moved from the `OpenPGP` trust object (there the hash of the floor was optional; here it is required):
//! the rule is the same for every kind of proof (a signature, a TUF chain).

use fs_kernel_signing::Digest;

use crate::{Claims, Seen, TrustRefusal};

/// What was accepted last: the file must not be below it.
#[derive(Debug, Clone, Copy)]
pub struct Floor<'a> {
    /// Its serial.
    pub serial: u64,
    /// Its SHA-256. Required: without it "same serial, other bytes" could not be seen, and every accepted file was
    /// measured. A memory that kept only the serial is corrected, not served.
    pub digest: &'a Digest,
}

impl<'a> From<&'a Seen> for Floor<'a> {
    fn from(seen: &'a Seen) -> Self {
        Self {
            serial: seen.serial,
            digest: &seen.digest,
        }
    }
}

/// What the module remembers of a source. Three states, closed: "first contact" and "my memory is lost" must never
/// be the same input, or a deleted store would let any old signed file in and make it the new floor.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Memory<'a> {
    /// The source was added and nothing was accepted from it yet. Only the module that has just added the source
    /// says this, explicitly; it is never a default of a missing value.
    FirstContact,
    /// The last accepted file of the source.
    Kept(Floor<'a>),
    /// A store of what was accepted exists or should, but it cannot be read (missing, deleted, corrupt, wrong
    /// shape). Every file is refused: the floor is unknown, so no file can be shown to be new.
    Unreadable,
}

impl<'a> From<&'a Seen> for Memory<'a> {
    fn from(seen: &'a Seen) -> Self {
        Self::Kept(Floor::from(seen))
    }
}

/// Memory, then serial against its floor, then expiry against `now` (seconds since the Unix epoch, UTC). `digest` is
/// the measured SHA-256 of the file in question.
///
/// Every trust object uses this as its claims check, and the read flow of a module applies it AGAIN with its own
/// memory, so an object that forgets it cannot let an old file through. An object whose own proof
/// carries a version and an expiry (TUF) applies its own on top; it never replaces this one.
///
/// Security floors (no profile may weaken them): an unreadable memory is refused; a file that states no expiry is
/// refused, because it would stay fresh for ever and a mirror could freeze a client on it.
///
/// # Errors
/// [`TrustRefusal::Failed`]: the memory is unreadable. [`TrustRefusal::Rollback`]: the serial is below the floor.
/// [`TrustRefusal::Forked`]: the serial of the floor with other bytes. [`TrustRefusal::NoExpiry`]: [`Claims::expires`]
/// is `None`. [`TrustRefusal::Expired`]: [`Claims::expires`] is not after `now`.
pub fn freshness(
    claims: Claims,
    digest: &Digest,
    memory: Memory<'_>,
    now: u64,
) -> Result<(), TrustRefusal> {
    match memory {
        Memory::Unreadable => {
            return Err(TrustRefusal::Failed(
                "the memory of this source cannot be read; first contact is not assumed".to_owned(),
            ));
        }
        Memory::Kept(old) => {
            if claims.serial < old.serial {
                return Err(TrustRefusal::Rollback {
                    seen: old.serial,
                    got: claims.serial,
                });
            }
            if claims.serial == old.serial && old.digest != digest {
                return Err(TrustRefusal::Forked {
                    serial: claims.serial,
                });
            }
        }
        Memory::FirstContact => {}
    }
    match claims.expires {
        None => Err(TrustRefusal::NoExpiry),
        Some(end) if end <= now => Err(TrustRefusal::Expired),
        Some(_) => Ok(()),
    }
}
