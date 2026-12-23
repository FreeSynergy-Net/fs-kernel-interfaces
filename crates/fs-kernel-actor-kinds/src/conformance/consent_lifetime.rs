//! The rows of the lifetime of a consent proof and of its id.
//!
//! Pattern: Template Method (a fixed list of rows) - run by `check_consent`.

use fs_kernel_types::Utc;

use super::Rows;
use crate::consent::{CONSENT_LIFETIME_CAP_MINUTES, ConsentLifetime, ProofId};

/// Rows of the lifetime and the id: `lifetime-default`, `lifetime-run`, `lifetime-cap`, `lifetime-profile`, `proof-id-zero`, `record-lifetime-cap`.
pub(super) fn lifetime_rows(rows: &mut Rows) {
    let issued = 1_000;
    let run_end = Utc::from_millis(issued + 3 * 60_000);
    for (lifetime, limit) in [
        (
            ConsentLifetime::new(Some(10_000), None),
            issued + 24 * 3_600_000,
        ),
        (
            ConsentLifetime::new(Some(10_000), Some(run_end)),
            run_end.millis(),
        ),
    ] {
        rows.check(
            super::consent::fixture(&lifetime)
                .is_some_and(|(long, _)| long.expires().millis() == limit),
            "record-lifetime-cap",
            &"a long profile outlived the cap or the run",
        );
    }

    let issued = Utc::from_millis(1_000_000);
    let minute = 60_000;
    rows.check(
        ConsentLifetime::new(None, None)
            .expires_from(issued)
            .millis()
            == issued.millis() + 10 * minute,
        "lifetime-default",
        &"the default is not ten minutes",
    );
    let run_end = Utc::from_millis(issued.millis() + 2 * minute);
    rows.check(
        ConsentLifetime::new(None, Some(run_end)).expires_from(issued) == run_end,
        "lifetime-run",
        &"a proof outlived its run",
    );
    rows.check(
        ConsentLifetime::new(Some(u32::MAX), None)
            .expires_from(issued)
            .millis()
            == issued.millis() + i64::from(CONSENT_LIFETIME_CAP_MINUTES) * minute
            && CONSENT_LIFETIME_CAP_MINUTES == 24 * 60,
        "lifetime-cap",
        &"the cap is not 24 hours",
    );
    rows.check(
        ConsentLifetime::new(Some(3), None)
            .expires_from(issued)
            .millis()
            == issued.millis() + 3 * minute,
        "lifetime-profile",
        &"the profile value was not used",
    );
    rows.check(
        ProofId::from_bytes([0; 16]).is_err() && ProofId::from_bytes([1; 16]).is_ok(),
        "proof-id-zero",
        &"the all-zero id",
    );
}
