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

/// Serial against `floor`, then expiry against `now` (seconds since the Unix epoch, UTC). `digest` is the measured
/// SHA-256 of the file in question.
///
/// Every trust object uses this as its claims check, and the read flow of a module applies it AGAIN with its own
/// memory as the floor, so an object that forgets it cannot let an old file through. An object whose own proof
/// carries a version and an expiry (TUF) applies its own on top; it never replaces this one.
///
/// # Errors
/// [`TrustRefusal::Rollback`]: the serial is below the floor. [`TrustRefusal::Forked`]: the serial of the floor with
/// other bytes. [`TrustRefusal::Expired`]: [`Claims::expires`] is not after `now`.
pub fn freshness(
    claims: Claims,
    digest: &Digest,
    floor: Option<Floor<'_>>,
    now: u64,
) -> Result<(), TrustRefusal> {
    if let Some(old) = floor {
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
    if claims.expires.is_some_and(|end| end <= now) {
        return Err(TrustRefusal::Expired);
    }
    Ok(())
}
