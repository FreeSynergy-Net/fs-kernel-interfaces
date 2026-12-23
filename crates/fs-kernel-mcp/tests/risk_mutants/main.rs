//! Mutants of the fake: a risk source with ONE rule broken must make the conformance rules red.
//!
//! Pattern: Decorator (an object around the fake that breaks one thing) + Strategy (each mutant is a `Fault`).
//! Red when the rules stop noticing a broken rule.
#![cfg(feature = "conformance")]

mod broken;

use broken::Broken;
use fs_kernel_mcp::RiskSource;
use fs_kernel_mcp::conformance::risk::{ConformanceFixture, run_conformance};
use fs_kernel_mcp::fake::{FakeRisk, FakeRiskFixture};

/// The ways to break the source, each with the rule that must catch it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Fault {
    UnknownIsRead,
    CaseInsensitiveLookup,
    PrefixLookup,
    TrimmedLookup,
    DownSourceAnswersRead,
    InventsRelease,
    InventsToolRelease,
    InventsFormat,
    BlankReason,
    FlakyMark,
    FlakyList,
    PhantomTarget,
    ListsWhenEmpty,
    PanicsOnEmptyPart,
}

fn caught_by(fault: Fault) -> &'static str {
    match fault {
        Fault::UnknownIsRead => "risk: an unknown target is never low",
        Fault::CaseInsensitiveLookup | Fault::PrefixLookup | Fault::TrimmedLookup => {
            "risk: a near miss of a marked target is never low"
        }
        Fault::DownSourceAnswersRead => "risk: a source that cannot answer is never low",
        Fault::InventsRelease | Fault::InventsToolRelease | Fault::InventsFormat => {
            "risk: a release, a format or a tool release is never made up"
        }
        Fault::BlankReason => "risk: a release carries a reason",
        Fault::FlakyMark | Fault::FlakyList => "risk: the same question has the same answer",
        Fault::PhantomTarget => "risk: every listed target answers",
        Fault::ListsWhenEmpty | Fault::PanicsOnEmptyPart => {
            "risk: a source that holds nothing marks nothing"
        }
    }
}

const ALL: [Fault; 14] = [
    Fault::UnknownIsRead,
    Fault::CaseInsensitiveLookup,
    Fault::PrefixLookup,
    Fault::TrimmedLookup,
    Fault::DownSourceAnswersRead,
    Fault::InventsRelease,
    Fault::InventsToolRelease,
    Fault::InventsFormat,
    Fault::BlankReason,
    Fault::FlakyMark,
    Fault::FlakyList,
    Fault::PhantomTarget,
    Fault::ListsWhenEmpty,
    Fault::PanicsOnEmptyPart,
];

/// The fake, broken the way `fault` says (the source that cannot answer is the broken one for `DownSourceAnswersRead`).
struct Mutant(Fault);

impl ConformanceFixture for Mutant {
    fn marked(&self) -> Box<dyn RiskSource> {
        Box::new(Broken::new(self.0, FakeRisk::sample()))
    }
    fn empty(&self) -> Box<dyn RiskSource> {
        Box::new(Broken::new(self.0, FakeRisk::empty()))
    }
    fn cannot_answer(&self) -> Option<Box<dyn RiskSource>> {
        Some(Box::new(Broken::new(self.0, FakeRisk::empty())))
    }
}

#[test]
fn every_mutant_is_caught_by_its_named_rule() {
    let clean = run_conformance(&FakeRiskFixture);
    assert!(clean.failures().is_empty(), "{:#?}", clean.failures());
    for fault in ALL {
        let report = run_conformance(&Mutant(fault));
        let rule = caught_by(fault);
        assert!(
            report.failures().iter().any(|f| f.starts_with(rule)),
            "{fault:?} was not caught by {rule:?}: {:#?}",
            report.failures()
        );
    }
}
