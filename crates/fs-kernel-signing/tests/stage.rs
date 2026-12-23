//! A stage hands out what was put in, under the hash of its proof; a withdrawal is seen by whoever holds it.

use std::collections::BTreeMap;
use std::sync::Arc;

use fs_kernel_registry::Keyed;
use fs_kernel_signing::{
    Digest, Fingerprint, Stage, Staged, Verified, Verifier, VerifyError, VerifyRequest,
};

fn fp() -> Fingerprint {
    Fingerprint::parse(&"ab".repeat(20)).expect("a fingerprint")
}

struct Bench;

impl Keyed for Bench {
    fn key(&self) -> &'static str {
        "bench"
    }
}

impl Verifier for Bench {
    fn verify(&self, request: &VerifyRequest<'_>) -> Result<Verified, VerifyError> {
        Verified::by(self, request.purpose, request.digest.clone(), fp())
            .ok_or(VerifyError::Missing)
    }
}

#[derive(Default)]
struct Shelf(BTreeMap<Digest, Arc<Staged>>);

impl Stage for Shelf {
    fn staged(&self, digest: &Digest) -> Option<Arc<Staged>> {
        self.0.get(digest).cloned()
    }
}

fn digest(digit: char) -> Digest {
    Digest::parse(&digit.to_string().repeat(64)).expect("a digest")
}

#[test]
fn what_waits_is_found_by_the_hash_of_its_proof_and_nothing_else() {
    let bytes = b"bytes".to_vec();
    let verified = Verified::by(
        &Bench,
        &fs_kernel_signing::Purpose::embedded(),
        Digest::of(&bytes),
        fp(),
    )
    .expect("a proof");
    let mut shelf = Shelf::default();
    shelf.0.insert(
        verified.digest().clone(),
        Arc::new(Staged::new(verified, bytes.clone()).expect("the proved bytes")),
    );
    let key = Digest::of(&bytes);
    let found = shelf.staged(&key).expect("it waits");
    assert_eq!(
        (found.bytes(), found.verified().digest()),
        (&b"bytes"[..], &key)
    );
    assert!(shelf.staged(&digest('b')).is_none());
}

#[test]
fn a_withdrawal_is_seen_by_the_one_who_already_holds_the_bytes() {
    let verified = Verified::by(
        &Bench,
        &fs_kernel_signing::Purpose::embedded(),
        Digest::of(&[]),
        fp(),
    )
    .expect("a proof");
    let staged = Arc::new(Staged::new(verified, Vec::new()).expect("the proved bytes"));
    let held = Arc::clone(&staged);
    assert!(!held.withdrawn());
    staged.withdraw();
    assert!(held.withdrawn());
}

#[test]
fn debug_shows_the_length_and_never_the_bytes() {
    let bytes = b"SECRET-PACKAGE-BYTES".to_vec();
    let verified = Verified::by(
        &Bench,
        &fs_kernel_signing::Purpose::embedded(),
        Digest::of(&bytes),
        fp(),
    )
    .expect("a proof");
    let shown = format!(
        "{:?}",
        Staged::new(verified, bytes).expect("the proved bytes")
    );
    assert!(
        shown.contains("bytes: 20") && !shown.contains("SECRET") && !shown.contains("83"),
        "{shown}"
    );
}

#[test]
fn a_request_carries_the_callers_time_only_when_it_was_given() {
    let digest = fs_kernel_signing::Digest::parse(&"ab".repeat(32)).expect("a digest");
    let path = std::path::Path::new("file");
    let purpose = fs_kernel_signing::Purpose::embedded();
    let plain = fs_kernel_signing::VerifyRequest::new(path, &digest, &purpose);
    assert_eq!(plain.now, None);
    assert_eq!(plain.at(1_800_000_000).now, Some(1_800_000_000));
}

#[test]
fn bytes_that_are_not_the_proved_ones_cannot_be_staged() {
    let proved = Digest::of(b"the checked package");
    let verified = Verified::by(
        &Bench,
        &fs_kernel_signing::Purpose::embedded(),
        proved.clone(),
        fp(),
    )
    .expect("a proof");
    let refused = Staged::new(verified, b"a swapped package".to_vec()).expect_err("other bytes");
    assert_eq!(
        (refused.proved, refused.offered),
        (proved, Digest::of(b"a swapped package"))
    );
}
