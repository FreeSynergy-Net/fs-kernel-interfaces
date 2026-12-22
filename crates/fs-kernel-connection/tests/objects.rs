//! The value objects refuse what they must.

use std::time::Duration;

use fs_kernel_connection::{
    BYTE_CAP_CEILING, ByteCap, CellParam, DateWindow, Etag, FetchRefusal, HeaderName, ParamMember,
    SourceParams, SourceRef, TIME_CAP_CEILING, TileParam, TimeCap,
};
use fs_kernel_types::Utc;
use fs_kernel_types::coded::ErrorCode;

#[test]
fn caps_are_never_zero_and_never_above_the_floor_ceiling() {
    assert!(ByteCap::new(0).is_err());
    assert!(ByteCap::new(BYTE_CAP_CEILING + 1).is_err());
    assert_eq!(
        ByteCap::new(10)
            .unwrap()
            .min(ByteCap::new(5).unwrap())
            .bytes(),
        5
    );
    assert!(TimeCap::new(Duration::ZERO).is_err());
    assert!(TimeCap::new(TIME_CAP_CEILING + Duration::from_secs(1)).is_err());
}

#[test]
fn parameters_are_typed_coarse_and_one_of_each_kind() {
    assert!(CellParam::from_hundredths(9_001, 0).is_err());
    assert!(CellParam::from_hundredths(0, -18_001).is_err());
    assert!(TileParam::new(23, 0, 0).is_err());
    assert!(TileParam::new(2, 4, 0).is_err());
    assert!(DateWindow::new(Utc::from_millis(5), Utc::from_millis(5)).is_err());
    let cell = ParamMember::Cell(CellParam::from_hundredths(5250, 720).unwrap());
    let tile = ParamMember::Tile(TileParam::new(3, 1, 2).unwrap());
    let one = SourceParams::none().with(cell).unwrap().with(tile).unwrap();
    let other = SourceParams::none().with(tile).unwrap().with(cell).unwrap();
    assert_eq!(one.cache_key(), other.cache_key());
    assert!(one.with(cell).is_err());
}

#[test]
fn names_tags_and_headers_are_checked_once() {
    assert!(SourceRef::parse("").is_err());
    assert!(SourceRef::parse("has space").is_err());
    assert!(Etag::parse("").is_err());
    assert!(Etag::parse("\u{7f}").is_err());
    assert!(HeaderName::parse("Cookie").unwrap().is_forbidden());
    assert!(HeaderName::parse("Authorization").unwrap().is_forbidden());
    assert!(HeaderName::parse("referer").unwrap().is_forbidden());
    assert!(!HeaderName::parse("User-Agent").unwrap().is_forbidden());
}

#[test]
fn the_refusal_words_are_stable_and_every_code_has_a_key() {
    assert_eq!(FetchRefusal::NotYetExpired.code(), "not-yet-expired");
    assert_eq!(FetchRefusal::ALL.len(), 14);
    for code in FetchRefusal::ALL {
        assert_eq!(
            fs_kernel_types::coded::message_key(*code),
            format!("connection-fetch-refusal-{}", code.code())
        );
    }
}

#[test]
fn a_byte_range_is_checked_and_builds_the_header() {
    use fs_kernel_connection::ByteRange;
    assert!(ByteRange::new(0, 0).is_err());
    assert!(ByteRange::new(u64::MAX, 1).is_err());
    assert!(ByteRange::new(u64::MAX - 5, 5).is_ok());
    let range = ByteRange::new(100, 50).unwrap();
    assert_eq!(range.http_header_value(), "bytes=100-149");
    let params = SourceParams::none()
        .with(ParamMember::Range(range))
        .unwrap();
    assert_eq!(params.byte_range(), Some(range));
    // A new member leaves the others alone: a cell and a range together are fine, two ranges are not.
    let cell = ParamMember::Cell(CellParam::from_hundredths(0, 0).unwrap());
    assert!(params.clone().with(cell).is_ok());
    assert!(params.with(ParamMember::Range(range)).is_err());
}
