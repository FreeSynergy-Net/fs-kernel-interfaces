//! The context of a conformance run: the fixture, the report and the small helpers the rules share.
//!
//! Pattern: Test helper (a setup that fails is a failure of the rule, never a panic).

use super::fixture::ConformanceFixture;
use crate::proposals_v1::{
    Audience, Capabilities, PersonRef, Proposal, ProposalDraft, ProposalSource, ProposalState,
    Reference,
};
use fs_fixture_kit::Supported;
use std::sync::atomic::{AtomicU64, Ordering};

/// The failed and the skipped rules of a run; empty `failures` means conformant.
#[derive(Debug, Default)]
#[must_use]
pub struct Report {
    /// Rules that failed.
    pub failures: Vec<String>,
    /// Rules a fixture could not set up; not a failure, but not proven either.
    pub skipped: Vec<String>,
    /// How many checks ran.
    pub checked: usize,
}

impl Report {
    /// Fully conformant: nothing failed, nothing skipped.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.failures.is_empty() && self.skipped.is_empty()
    }
}

static RUNS: AtomicU64 = AtomicU64::new(0);

/// Fixture, report and a counter for the names of one run.
pub(crate) struct Cx<'a> {
    pub fx: &'a dyn ConformanceFixture,
    pub report: Report,
    n: u32,
    /// Tells this run from every other on the same home.
    run: u64,
}

/// Whether the capability is listed as offered.
pub(crate) fn offers(caps: &Capabilities, name: &str) -> bool {
    caps.0.iter().any(|(n, on)| n == name && *on)
}

impl<'a> Cx<'a> {
    pub(crate) fn new(fx: &'a dyn ConformanceFixture) -> Self {
        Self {
            fx,
            report: Report::default(),
            n: 0,
            run: RUNS.fetch_add(1, Ordering::Relaxed),
        }
    }

    pub(crate) fn ensure(&mut self, ok: bool, rule: &str) {
        self.report.checked += 1;
        if !ok {
            self.report.failures.push(rule.to_owned());
        }
    }

    pub(crate) fn skip(&mut self, rule: &str) {
        self.report.skipped.push(rule.to_owned());
    }

    /// Say who asks from now on. `false` = cannot (the rule is skipped) or failed (the rule failed).
    pub(crate) async fn sit(&mut self, who: &PersonRef, rule: &str) -> bool {
        match self.fx.act_as(who).await {
            Supported::Done => true,
            Supported::Unsupported => {
                self.skip(rule);
                false
            }
            Supported::Failed(why) => {
                self.ensure(false, &format!("{rule}: the seat move failed: {why}"));
                false
            }
        }
    }

    /// A fresh IRI of this run: `https://conformance.example/zzconf-<run>-<n>/<label>`.
    pub(crate) fn iri(&mut self, label: &str) -> Reference {
        self.n += 1;
        super::scenes::iri(&format!(
            "https://conformance.example/zzconf-{}-{}/{label}",
            self.run, self.n
        ))
    }

    /// A draft of `who` with an offer of five pieces, named for this run.
    pub(crate) fn draft(&mut self, who: &PersonRef) -> ProposalDraft {
        let id = self.iri("primary");
        super::scenes::draft(who, id)
    }

    /// A proposal of `who` in state `Draft`; the seat must already be `who`.
    pub(crate) async fn created(
        &mut self,
        who: &PersonRef,
        audience: Audience,
        rule: &str,
    ) -> Option<Proposal> {
        let mut d = self.draft(who);
        d.audience = audience;
        let made = self.fx.source().create(d).await;
        self.ensure(made.is_ok(), &format!("{rule}: setup, create a draft"));
        made.ok()
    }

    /// A proposal of `who` in state `Open`; the seat must already be `who`.
    pub(crate) async fn opened(
        &mut self,
        who: &PersonRef,
        audience: Audience,
        rule: &str,
    ) -> Option<Proposal> {
        let p = self.created(who, audience, rule).await?;
        let s = self.fx.source();
        let open = s.set_state(&p.id, p.revision, ProposalState::Open).await;
        self.ensure(open.is_ok(), &format!("{rule}: setup, open the draft"));
        open.ok()
    }

    /// The source of the home as seen by whoever sits now.
    pub(crate) fn source(&self) -> Box<dyn ProposalSource> {
        self.fx.source()
    }
}
