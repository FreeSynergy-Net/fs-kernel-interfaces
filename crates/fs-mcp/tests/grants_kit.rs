//! The conformance rules of `Grants` against the fake, `DenyAll` and fixtures that offer less.
//!
//! Pattern: none (tests). Red when the fake breaks a rule, or when the rules stop noticing.
//! `DenyAll` is the only implementor of `Grants` in this crate besides the fake: the kit runs on both, and on `DenyAll`
//! the rules that need a grant are skipped.
#![cfg(all(feature = "conformance", feature = "generated"))]

use fs_kernel_mcp::conformance::grants::{ConformanceFixture, run_conformance};
use fs_kernel_mcp::fake::FakeGrantsFixture;
use fs_kernel_mcp::serve::{DenyAll, Grants, PlacePath, Recipient, ToolName};

#[test]
fn the_fake_passes_every_rule_except_the_named_skips() {
    let report = run_conformance(&FakeGrantsFixture);
    assert!(
        report.failures().is_empty(),
        "failed: {:#?}",
        report.failures()
    );
    assert!(
        report.checked() >= 120,
        "only {} checks ran",
        report.checked()
    );
    // no point is left open any more: a grant for a place is exact, and an empty grant cannot exist
    assert!(report.skipped().is_empty(), "{:#?}", report.skipped());
    assert!(report.is_complete());
}

/// `DenyAll` as a fixture: it can make no grant.
struct DenyAllFixture;

impl ConformanceFixture for DenyAllFixture {
    fn nobody(&self) -> Box<dyn Grants> {
        Box::new(DenyAll)
    }
}

#[test]
fn deny_all_passes_what_it_can_and_skips_the_rest() {
    let report = run_conformance(&DenyAllFixture);
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 45,
        "only {} checks ran",
        report.checked()
    );
    for part in ["cannot make a grant", "cannot revoke"] {
        assert!(
            report.skipped().iter().any(|s| s.contains(part)),
            "no skip names {part}: {:#?}",
            report.skipped()
        );
    }
    assert!(!report.is_complete());
}

/// Offers a grant but no revocation.
struct NoRevoke;

impl ConformanceFixture for NoRevoke {
    fn nobody(&self) -> Box<dyn Grants> {
        FakeGrantsFixture.nobody()
    }
    fn granting(
        &self,
        who: &Recipient,
        tool: &ToolName,
        path: &PlacePath,
    ) -> Option<Box<dyn Grants>> {
        FakeGrantsFixture.granting(who, tool, path)
    }
}

#[test]
fn a_fixture_that_cannot_revoke_is_skipped_never_passed() {
    let report = run_conformance(&NoRevoke);
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(report.skipped().iter().any(|s| s.contains("cannot revoke")));
    assert!(!report.is_complete());
}

#[test]
fn a_second_run_passes_too() {
    let (first, again) = (
        run_conformance(&FakeGrantsFixture),
        run_conformance(&FakeGrantsFixture),
    );
    assert!(first.failures().is_empty() && again.failures().is_empty());
    assert_eq!(first.checked(), again.checked());
}
