//! The blob lifecycle: the fake passes every row, every mutant breaks the row named for it, and a provider that does not override
//! `delete_blob` says `Unsupported`.
//! Pattern: Conformance run + mutant table. Needs feature `fake`.
#![cfg(feature = "fake")]

use fs_kernel_storage::conformance::{BlobFixture, run_blob_lifecycle};
use fs_kernel_storage::{
    BlobDrop, BlobFault, BlobLifecycle, Ctl, Error, FakeBlobs, FakeStorage, blob_rules_for, sample,
};
use fs_kernel_types::BasicValue;

fn fixture(fault: Option<BlobFault>) -> BlobFixture {
    let s = sample();
    let mut base = FakeBlobs::new(&s.anna);
    if let Some(f) = fault {
        base = base.with_fault(f);
    }
    BlobFixture {
        other: Box::new(base.as_person(&s.ben)),
        plain: Box::new(FakeStorage::new(&s.anna)),
        mine: Box::new(base),
    }
}

const ALL: &[BlobFault] = &[
    BlobFault::KeepsBytes,
    BlobFault::SecondDeleteFails,
    BlobFault::ForeignForbidden,
    BlobFault::DeletesAllOwners,
    BlobFault::BadRange,
];

#[tokio::test]
async fn the_fake_passes_every_blob_row() {
    let r = run_blob_lifecycle(&|| fixture(None)).await;
    assert!(r.failures().is_empty(), "failed: {:?}", r.failures());
    assert_eq!(
        r.passed().len(),
        6,
        "every row ran and held: {:?}",
        r.passed()
    );
}

#[tokio::test]
async fn every_blob_mutant_breaks_the_row_named_for_it() {
    for &fault in ALL {
        let r = run_blob_lifecycle(&|| fixture(Some(fault))).await;
        assert!(
            blob_rules_for(fault).iter().all(|w| r.failed(w)),
            "{fault:?} survived {:?}; failed: {:?}",
            blob_rules_for(fault),
            r.failures()
        );
    }
}

#[tokio::test]
async fn a_provider_that_does_not_override_stays_unsupported() {
    let s = sample();
    let plain = FakeStorage::new(&s.anna);
    let never = fs_kernel_types::FileRef {
        iri: fs_kernel_types::Reference::parse(&format!("urn:sha256:{}", "0".repeat(64)))
            .expect("iri"),
        sha256: [0; 32],
        media_type: fs_kernel_types::MediaType("application/octet-stream".to_owned()),
    };
    let got = plain.delete_blob(&never, &Ctl::none()).await;
    assert!(matches!(got, Err(Error::Unsupported { .. })));
}

#[tokio::test]
async fn deleting_an_own_blob_answers_dropped() {
    let s = sample();
    let blob = FakeBlobs::new(&s.anna);
    let facts = {
        use fs_kernel_storage::{BlobOpts, ByteCount, MemSource, StorageProvider};
        let opts = BlobOpts::new(
            ByteCount::new(64),
            std::time::Duration::from_secs(5),
            std::time::Duration::from_secs(30),
        );
        blob.store_blob(&mut MemSource::from(b"x".to_vec()), &opts, &Ctl::none())
            .await
            .expect("stored")
    };
    let got = blob.delete_blob(facts.file_ref(), &Ctl::none()).await;
    assert_eq!(got.expect("dropped"), BlobDrop::Dropped);
}
