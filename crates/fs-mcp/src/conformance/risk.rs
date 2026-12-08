//! The rows of `RiskSource`: nothing is marked or released that nobody wrote down.
//!
//! Pattern: Strategy - each implementor supplies its source and its samples behind [`RiskFixture`].

use fs_conformance::{Need, Rule, Suite, SuiteId};

use super::row::{Checked, Not, hold, row};
use crate::{RiskSource, Target};

/// The samples.
#[derive(Clone, Debug)]
pub struct RiskCase {
    /// Targets that carry a mark or a release in this source.
    pub written: Vec<Target>,
    /// Neighbours of written targets (same file or owner) that nobody wrote anything for.
    pub neighbours: Vec<Target>,
}

/// Pattern: Strategy - one implementor of [`RiskSource`], as the kit sees it.
pub trait RiskFixture {
    /// The source.
    fn source(&self) -> &dyn RiskSource;
    /// The samples.
    fn case(&self) -> &RiskCase;
}

pub mod rows {
    //! The ids of the rows of [`RiskSuite`](super::RiskSuite).
    use fs_conformance::RuleId;
    /// An unwritten target has no mark.
    pub const NO_MARK: RuleId = RuleId::new("risk.unwritten-has-no-mark");
    /// An unwritten target has no release of any sort and no format.
    pub const NO_RELEASE: RuleId = RuleId::new("risk.unwritten-has-no-release");
    /// A release says why; a tool release names where and which places.
    pub const REASONED: RuleId = RuleId::new("risk.release-is-reasoned");
    /// What is written is listed, so a mark that points at nothing can be found.
    pub const LISTED: RuleId = RuleId::new("risk.written-is-listed");
}
use rows::{LISTED, NO_MARK, NO_RELEASE, REASONED};

/// The neighbours of the case and two targets no contract has.
fn unwritten(case: &RiskCase) -> Result<Vec<Target>, Not> {
    if case.neighbours.is_empty() {
        return Err(Not::Missing(Need::new("risk.neighbours")));
    }
    let mut all = case.neighbours.clone();
    all.push(Target::owner("kit-no-such-file", "Nobody"));
    all.push(Target::item("kit-no-such-file", "Nobody", "nothing"));
    Ok(all)
}

fn no_mark<F: RiskFixture>(f: &mut F) -> Checked {
    let targets = unwritten(f.case())?;
    hold(
        targets.iter().all(|t| f.source().mark(t).is_none()),
        "a mark nobody wrote",
    )
}

fn no_release<F: RiskFixture>(f: &mut F) -> Checked {
    let targets = unwritten(f.case())?;
    hold(
        targets.iter().all(|t| {
            let source = f.source();
            source.release(t).is_none()
                && source.format(t).is_none()
                && source.tool_release(t).is_none()
        }),
        "a release or format nobody wrote",
    )
}

fn reasoned<F: RiskFixture>(f: &mut F) -> Checked {
    let blank = |text: &str| text.trim().is_empty();
    for target in f.source().targets() {
        if let Some(reason) = f.source().release(&target) {
            hold(!blank(&reason), "a release without a reason")?;
        }
        if let Some(format) = f.source().format(&target) {
            hold(!blank(&format), "a format without a name")?;
        }
        if let Some(tool) = f.source().tool_release(&target) {
            hold(
                !blank(&tool.reason)
                    && !blank(&tool.source)
                    && !tool.paths.is_empty()
                    && !tool.paths.iter().any(|p| blank(p)),
                "a tool release without reason, source or places",
            )?;
        }
    }
    Ok(())
}

fn listed<F: RiskFixture>(f: &mut F) -> Checked {
    let written = &f.case().written;
    if written.is_empty() {
        return Err(Not::Missing(Need::new("risk.written")));
    }
    let listed = f.source().targets();
    hold(
        written.iter().all(|t| listed.contains(t)),
        "a written target is not listed",
    )
}

row!(NoMark, RiskFixture, NO_MARK, no_mark);
row!(NoRelease, RiskFixture, NO_RELEASE, no_release);
row!(Reasoned, RiskFixture, REASONED, reasoned);
row!(Listed, RiskFixture, LISTED, listed);

/// The rows of [`rows`], for every source of marks.
#[derive(Clone, Copy, Debug)]
pub struct RiskSuite;

impl<F: RiskFixture> Suite<F> for RiskSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("risk-source")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(NoMark),
            Box::new(NoRelease),
            Box::new(Reasoned),
            Box::new(Listed),
        ]
    }
}
