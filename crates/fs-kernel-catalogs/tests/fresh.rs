//! `freshness`: the one claims check of every trust object and of every read flow.

use fs_kernel_catalogs::{Claims, Floor, Seen, TrustRefusal, freshness};
use fs_kernel_signing::Digest;

fn digest(last: char) -> Digest {
    Digest::parse(&format!("{}{last}", "a".repeat(63))).expect("a digest")
}

fn claims(serial: u64, expires: Option<u64>) -> Claims {
    Claims { serial, expires }
}

const NOW: u64 = 1_000;

#[test]
fn first_contact_only_asks_for_the_expiry() {
    assert_eq!(freshness(claims(1, None), &digest('1'), None, NOW), Ok(()));
    assert_eq!(
        freshness(claims(1, Some(NOW + 1)), &digest('1'), None, NOW),
        Ok(())
    );
    // "not after now": the last second is over
    for end in [NOW, NOW - 1, 0] {
        assert_eq!(
            freshness(claims(1, Some(end)), &digest('1'), None, NOW),
            Err(TrustRefusal::Expired)
        );
    }
}

#[test]
fn a_serial_below_the_floor_is_a_rollback_whatever_the_bytes() {
    let seen = Seen {
        serial: 7,
        digest: digest('1'),
    };
    for bytes in ['1', '2'] {
        assert_eq!(
            freshness(
                claims(6, None),
                &digest(bytes),
                Some(Floor::from(&seen)),
                NOW
            ),
            Err(TrustRefusal::Rollback { seen: 7, got: 6 })
        );
    }
}

#[test]
fn the_same_serial_is_the_same_file_or_a_fork() {
    let seen = Seen {
        serial: 7,
        digest: digest('1'),
    };
    let floor = Floor::from(&seen);
    assert_eq!(
        freshness(claims(7, None), &digest('1'), Some(floor), NOW),
        Ok(())
    );
    assert_eq!(
        freshness(claims(7, None), &digest('2'), Some(floor), NOW),
        Err(TrustRefusal::Forked { serial: 7 })
    );
    // a floor without a kept hash cannot see the fork; it still stops the rollback
    let blind = Floor {
        serial: 7,
        digest: None,
    };
    assert_eq!(
        freshness(claims(7, None), &digest('2'), Some(blind), NOW),
        Ok(())
    );
    assert!(freshness(claims(6, None), &digest('2'), Some(blind), NOW).is_err());
}

#[test]
fn a_newer_file_passes_and_the_serial_is_asked_before_the_expiry() {
    let seen = Seen {
        serial: 7,
        digest: digest('1'),
    };
    let floor = Floor::from(&seen);
    assert_eq!(
        freshness(claims(8, Some(NOW + 1)), &digest('2'), Some(floor), NOW),
        Ok(())
    );
    assert_eq!(
        freshness(claims(8, Some(NOW)), &digest('2'), Some(floor), NOW),
        Err(TrustRefusal::Expired)
    );
    assert_eq!(
        freshness(claims(6, Some(NOW)), &digest('2'), Some(floor), NOW),
        Err(TrustRefusal::Rollback { seen: 7, got: 6 })
    );
}
