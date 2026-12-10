//! `freshness`: the one claims check of every trust object and of every read flow.

use fs_kernel_catalogs::{Claims, Memory, Seen, TrustRefusal, freshness};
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
    assert_eq!(
        freshness(
            claims(1, Some(NOW + 1)),
            &digest('1'),
            Memory::FirstContact,
            NOW
        ),
        Ok(())
    );
    // "not after now": the last second is over
    for end in [NOW, NOW - 1, 0] {
        assert_eq!(
            freshness(
                claims(1, Some(end)),
                &digest('1'),
                Memory::FirstContact,
                NOW
            ),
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
                claims(6, Some(NOW + 1)),
                &digest(bytes),
                Memory::from(&seen),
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
    let floor = Memory::from(&seen);
    assert_eq!(
        freshness(claims(7, Some(NOW + 1)), &digest('1'), floor, NOW),
        Ok(())
    );
    assert_eq!(
        freshness(claims(7, Some(NOW + 1)), &digest('2'), floor, NOW),
        Err(TrustRefusal::Forked { serial: 7 })
    );
}

#[test]
fn a_newer_file_passes_and_the_serial_is_asked_before_the_expiry() {
    let seen = Seen {
        serial: 7,
        digest: digest('1'),
    };
    let floor = Memory::from(&seen);
    assert_eq!(
        freshness(claims(8, Some(NOW + 1)), &digest('2'), floor, NOW),
        Ok(())
    );
    assert_eq!(
        freshness(claims(8, Some(NOW)), &digest('2'), floor, NOW),
        Err(TrustRefusal::Expired)
    );
    assert_eq!(
        freshness(claims(6, Some(NOW)), &digest('2'), floor, NOW),
        Err(TrustRefusal::Rollback { seen: 7, got: 6 })
    );
}

#[test]
fn a_file_without_an_expiry_is_refused_in_every_state_it_could_hide_in() {
    let seen = Seen {
        serial: 7,
        digest: digest('1'),
    };
    assert_eq!(
        freshness(claims(1, None), &digest('1'), Memory::FirstContact, NOW),
        Err(TrustRefusal::NoExpiry)
    );
    assert_eq!(
        freshness(claims(7, None), &digest('1'), Memory::from(&seen), NOW),
        Err(TrustRefusal::NoExpiry)
    );
}

#[test]
fn a_memory_that_cannot_be_read_is_never_first_contact() {
    // An old, validly signed file that first contact would let in, and the one a kept floor would refuse.
    for (serial, bytes) in [(1, '1'), (9, '9')] {
        let got = freshness(
            claims(serial, Some(NOW + 1)),
            &digest(bytes),
            Memory::Unreadable,
            NOW,
        );
        assert!(matches!(got, Err(TrustRefusal::Failed(_))), "{got:?}");
    }
    assert_eq!(
        freshness(
            claims(1, Some(NOW + 1)),
            &digest('1'),
            Memory::FirstContact,
            NOW
        ),
        Ok(())
    );
}
