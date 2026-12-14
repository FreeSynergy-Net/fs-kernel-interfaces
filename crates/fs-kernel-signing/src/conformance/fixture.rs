//! What an implementor under test offers to the conformance rules.
//!
//! Pattern: Adapter (the rules talk to this trait, an implementor adapts itself to it). Every hook after the first
//! group has a default that says "cannot": the rules that need it are SKIPPED, never passed.
//!
//! The contract has no clock hook and no seat: a verifier judges at `VerifyRequest::now`, which the request carries,
//! so a time-bound proof is made through [`ConformanceFixture::sign_until`] and judged at a time the kit passes. A
//! verifier whose signatures cannot expire leaves that hook out.

use std::path::PathBuf;
use std::sync::Arc;

use crate::{KeyRef, SignError, SignRequest, Signature, Signer, Stage, Staged, Verifier};

/// Pattern: Adapter - The signer, verifier and stage under test, for DETACHED signatures.
pub trait ConformanceFixture: Send + Sync {
    /// The signer. It has the keys [`Self::key`], [`Self::other_key`] and [`Self::revoked_key`] name.
    fn signer(&self) -> Box<dyn Signer>;

    /// The verifier of the same kind. It trusts [`Self::key`] and nothing else a signer made, and lists
    /// [`Self::revoked_key`] as revoked.
    fn verifier(&self) -> Box<dyn Verifier>;

    /// A new, empty stage.
    fn stage(&self) -> Box<dyn Stage>;

    /// A directory the kit may write below (a fresh sub-directory per file). Never a shared or world-writable path.
    fn workdir(&self) -> PathBuf;

    /// A key the signer has and the verifier trusts.
    fn key(&self) -> KeyRef;

    /// A key the signer has and the verifier does NOT trust. `None`: the rules of other keys are skipped.
    fn other_key(&self) -> Option<KeyRef> {
        None
    }

    /// A key the signer has and the verifier has revoked. `None`: the rules of revoked keys are skipped.
    fn revoked_key(&self) -> Option<KeyRef> {
        None
    }

    /// A signer whose key store cannot be reached or says no to everything. `None`: the rule is skipped.
    fn unreachable_signer(&self) -> Option<Box<dyn Signer>> {
        None
    }

    /// Signs like the signer (with the key of the request), and the signature stops counting after `until` (Unix seconds).
    /// `None`: this kind has no time-bound proofs, and the rules of expiry are skipped.
    fn sign_until(
        &self,
        _request: &SignRequest<'_>,
        _until: u64,
    ) -> Option<Result<Signature, SignError>> {
        None
    }

    /// A stage that holds all of `held`, each under the hash of its proof. `None`: the rules of a filled stage are
    /// skipped.
    fn stage_holding(&self, _held: &[Arc<Staged>]) -> Option<Box<dyn Stage>> {
        None
    }
}
