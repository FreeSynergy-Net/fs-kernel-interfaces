//! The rules of the transport and the gate against the fake: every row passes.
//!
//! Pattern: Template method client (runs the kit as an implementer would).

mod common;

use fs_kernel_llm::conformance::{FakeFixture, run_transport_conformance};

#[test]
fn the_fake_passes_every_rule() {
    let report = common::block_on(run_transport_conformance(&FakeFixture::default()));
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 70,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.skipped().is_empty(), "{:#?}", report.skipped());
    assert_eq!(
        report.unverifiable().len(),
        0,
        "{:#?}",
        report.unverifiable()
    );
}
