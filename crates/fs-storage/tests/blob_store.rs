//! The values of `store_blob` and the refusing default: a provider that does not store by content says `Unsupported`, never a half answer.
//! Pattern: Value Object tests + the Null Object default of a new trait method. Needs feature `fake`.
#![cfg(feature = "fake")]

use std::time::Duration;

use fs_kernel_storage::{
    BlobOpts, ByteCount, Ctl, Error, FakeStorage, ImageSize, MemSource, StorageProvider, sample,
};

#[test]
fn an_image_size_is_never_zero() {
    assert!(ImageSize::new(0, 10).is_none());
    assert!(ImageSize::new(10, 0).is_none());
    let size = ImageSize::new(640, 480).expect("a size");
    assert_eq!((size.width(), size.height()), (640, 480));
}

#[test]
fn the_limits_are_what_the_module_handed_in_and_a_claim_is_only_a_claim() {
    let opts = BlobOpts::new(
        ByteCount::new(64),
        Duration::from_secs(5),
        Duration::from_secs(60),
    );
    assert!(opts.claimed.is_none());
    let claimed = opts.claiming(fs_kernel_storage::MediaType("image/png".to_owned()));
    assert!(claimed.claimed.is_some());
}

#[tokio::test]
async fn a_provider_that_does_not_store_by_content_says_unsupported() {
    let s = sample();
    let provider = FakeStorage::new(&s.anna);
    let mut src = MemSource::from(b"bytes".to_vec());
    let opts = BlobOpts::new(
        ByteCount::new(64),
        Duration::from_secs(5),
        Duration::from_secs(60),
    );
    let got = provider.store_blob(&mut src, &opts, &Ctl::none()).await;
    assert!(matches!(got, Err(Error::Unsupported { .. })));
}
