//! The conformance rules of the proposals against the fake (and against a provider that carries nothing).
//!
//! Pattern: none (tests). Red when the fake breaks a rule, or when the rules stop noticing.
use async_trait::async_trait;
use fs_kernel_fixture_kit::{FixtureSeat, Supported};
use fs_kernel_proposal_directory::conformance::{ConformanceFixture, run_conformance};
use fs_kernel_proposal_directory::fake::FakeProposals;
use fs_kernel_proposal_directory::proposals_v1::*;

#[tokio::test]
async fn the_fake_passes_every_rule() {
    let report = run_conformance(&FakeProposals::new()).await;
    assert!(
        report.failures().is_empty(),
        "failed: {:#?}",
        report.failures()
    );
    // The one named skip: no trait call makes an agreement on a draft yet.
    assert_eq!(
        report.skipped().len(),
        1,
        "skipped: {:#?}",
        report.skipped()
    );
    assert!(
        report.skipped()[0]
            .as_str()
            .starts_with("delete_draft: a draft with an agreement"),
        "skipped: {:#?}",
        report.skipped()
    );
    assert!(
        report.checked() >= 100,
        "only {} checks ran",
        report.checked()
    );
}

#[tokio::test]
async fn a_second_run_on_the_same_home_passes_too() {
    let fx = FakeProposals::new();
    let first = run_conformance(&fx).await;
    let again = run_conformance(&fx).await;
    assert!(
        first.failures().is_empty() && again.failures().is_empty(),
        "{:#?}",
        again.failures()
    );
}

/// Reads nothing, writes nothing, and cannot move the seat (all defaults).
struct Nothing;

#[async_trait]
impl ProposalSource for Nothing {
    fn capabilities(&self) -> Capabilities {
        Capabilities(Vec::new())
    }
    async fn get(&self, _id: &Reference) -> Result<Proposal> {
        Err(Error::NotFound)
    }
    async fn search(
        &self,
        _q: &ProposalQuery,
        _from: Option<PageCursor>,
        _limit: u32,
    ) -> Result<Page<Proposal>> {
        Err(Error::NotFound)
    }
}

struct NothingFixture;

impl FixtureSeat<PersonRef> for NothingFixture {}

impl ConformanceFixture for NothingFixture {
    fn source(&self) -> Box<dyn ProposalSource> {
        Box::new(Nothing)
    }
}

/// Can move the seat, but is a provider without writing: the Null object rules run, the rest is skipped.
struct ReadOnly(FakeProposals);

#[async_trait]
impl FixtureSeat<PersonRef> for ReadOnly {
    async fn act_as(&self, who: &PersonRef) -> Supported {
        self.0.act_as(who).await
    }
}

impl ConformanceFixture for ReadOnly {
    fn source(&self) -> Box<dyn ProposalSource> {
        Box::new(Nothing)
    }
}

#[tokio::test]
async fn a_provider_without_a_seat_is_skipped_never_passed() {
    let report = run_conformance(&NothingFixture).await;
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(!report.skipped().is_empty() && !report.is_complete());
}

#[tokio::test]
async fn a_read_only_provider_that_reads_nothing_fails_and_checks_the_null_object() {
    let report = run_conformance(&ReadOnly(FakeProposals::new())).await;
    assert!(
        report
            .failures()
            .iter()
            .any(|f| f.starts_with("capabilities")),
        "{:#?}",
        report.failures()
    );
    assert!(report.checked() >= 5, "{}", report.checked());
    assert!(!report.is_complete());
}
