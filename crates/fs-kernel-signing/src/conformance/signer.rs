//! The refusing rows of `Signer`.
//!
//! Pattern: Strategy - each implementor supplies its signer and its samples behind [`SignerFixture`].

use std::path::PathBuf;

use fs_conformance::{Rule, Suite, SuiteId};

use super::row::{Checked, hold, row};
use crate::{Digest, KeyRef, SignError, SignRequest, SignatureKind, Signer};

/// The samples.
#[derive(Clone, Debug)]
pub struct SignerCase {
    /// A file.
    pub artifact: PathBuf,
    /// Its hash.
    pub digest: Digest,
    /// A hash that is not its hash.
    pub other_digest: Digest,
    /// A key the signer has.
    pub key: KeyRef,
    /// A name the signer has no key for.
    pub unknown: KeyRef,
    /// The private bytes of the TEST key `key`, to see that they never come out. Never a real key.
    pub secret: Vec<u8>,
}

/// Pattern: Strategy - one implementor of [`Signer`], as the kit sees it.
pub trait SignerFixture {
    /// The signer.
    fn signer(&self) -> &dyn Signer;
    /// The samples.
    fn case(&self) -> &SignerCase;
}

pub mod rows {
    //! The ids of the rows of [`SignerSuite`](super::SignerSuite).
    use fs_conformance::RuleId;
    /// No signer stands under the kind `none`.
    pub const NOT_NONE: RuleId = RuleId::new("signer.not-none");
    /// An unknown key name signs nothing and gives no public key.
    pub const UNKNOWN_KEY: RuleId = RuleId::new("signer.refuses-unknown-key");
    /// A file without the named hash is not signed.
    pub const DIGEST: RuleId = RuleId::new("signer.refuses-other-hash");
    /// No answer carries the private bytes.
    pub const NO_SECRET: RuleId = RuleId::new("signer.no-secret-in-answers");
}
use rows::{DIGEST, NO_SECRET, NOT_NONE, UNKNOWN_KEY};

fn not_none<F: SignerFixture>(f: &mut F) -> Checked {
    hold(
        f.signer().key() != SignatureKind::NONE,
        "a signer for no signature",
    )
}

fn unknown_key<F: SignerFixture>(f: &mut F) -> Checked {
    let case = f.case();
    let signed = f.signer().sign(&SignRequest {
        artifact: &case.artifact,
        digest: &case.digest,
        key: &case.unknown,
    });
    hold(
        matches!(signed, Err(SignError::UnknownKey(_))),
        "signed, or not UnknownKey",
    )?;
    hold(
        matches!(
            f.signer().public_key(&case.unknown),
            Err(SignError::UnknownKey(_))
        ),
        "a public key for an unknown name",
    )
}

fn digest<F: SignerFixture>(f: &mut F) -> Checked {
    let case = f.case();
    let signed = f.signer().sign(&SignRequest {
        artifact: &case.artifact,
        digest: &case.other_digest,
        key: &case.key,
    });
    hold(
        signed == Err(SignError::DigestMismatch),
        "another hash is not DigestMismatch",
    )
}

fn contains(text: &[u8], secret: &[u8]) -> bool {
    !secret.is_empty() && text.windows(secret.len()).any(|w| w == secret)
}

fn no_secret<F: SignerFixture>(f: &mut F) -> Checked {
    let case = f.case();
    hold(!case.secret.is_empty(), "the case names no secret bytes")?;
    let public = f
        .signer()
        .public_key(&case.key)
        .map_err(|_| "no public key of the known key")?;
    hold(
        !contains(&public.bytes, &case.secret)
            && !contains(public.fingerprint.as_bytes(), &case.secret),
        "the public half carries the private bytes",
    )?;
    for (digest, key) in [
        (&case.digest, &case.key),
        (&case.other_digest, &case.key),
        (&case.digest, &case.unknown),
    ] {
        let answer = f.signer().sign(&SignRequest {
            artifact: &case.artifact,
            digest,
            key,
        });
        hold(
            !contains(format!("{answer:?}").as_bytes(), &case.secret),
            "an answer carries the private bytes",
        )?;
    }
    Ok(())
}

row!(NotNone, SignerFixture, NOT_NONE, not_none);
row!(UnknownKey, SignerFixture, UNKNOWN_KEY, unknown_key);
row!(OtherDigest, SignerFixture, DIGEST, digest);
row!(NoSecret, SignerFixture, NO_SECRET, no_secret);

/// The rows of [`rows`], for every signer.
#[derive(Clone, Copy, Debug)]
pub struct SignerSuite;

impl<F: SignerFixture> Suite<F> for SignerSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("signer")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(NotNone),
            Box::new(UnknownKey),
            Box::new(OtherDigest),
            Box::new(NoSecret),
        ]
    }
}
