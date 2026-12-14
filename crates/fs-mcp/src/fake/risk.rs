//! `FakeRisk`: marks kept in memory, for tests of the callers and as the reference that passes every rule.
//!
//! Pattern: Fake (test double) behind `RiskSource`. Exact lookup by target; an unknown target has no mark (so the
//! generator counts it `unknown`).

use std::collections::HashMap;

use crate::conformance::risk::ConformanceFixture;
use crate::{Mark, RiskClass, RiskSource, Target};

/// Marks, releases and formats of a few targets.
#[derive(Clone, Debug, Default)]
pub struct FakeRisk {
    marks: HashMap<Target, Mark>,
    releases: HashMap<Target, String>,
    formats: HashMap<Target, String>,
}

impl FakeRisk {
    /// A source that holds nothing.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// A source with targets of every class, a release and a format.
    #[must_use]
    pub fn sample() -> Self {
        let mut me = Self::default();
        for (name, class) in [
            ("get", RiskClass::Read),
            ("create", RiskClass::Add),
            ("edit", RiskClass::Change),
            ("delete", RiskClass::Destructive),
            ("send", RiskClass::ActsInName),
            ("claim", RiskClass::Excluded),
            ("odd", RiskClass::Unknown),
        ] {
            me.marks
                .insert(Target::item("tasks", "Items", name), mark(class));
        }
        me.marks
            .insert(Target::owner("tasks", "Roles"), mark(RiskClass::Excluded));
        me.marks.insert(
            Target::item("tasks", "Items", "list.filter"),
            mark(RiskClass::Read),
        );
        me.releases.insert(
            Target::item("tasks", "Items", "key"),
            "a label key, not key material".to_owned(),
        );
        me.formats.insert(
            Target::item("tasks", "Items", "notes"),
            "markdown".to_owned(),
        );
        me
    }
}

fn mark(class: RiskClass) -> Mark {
    Mark {
        class,
        capability: None,
        resource: false,
        reason: (class == RiskClass::Excluded).then(|| "admin".to_owned()),
    }
}

impl RiskSource for FakeRisk {
    fn mark(&self, target: &Target) -> Option<Mark> {
        self.marks.get(target).cloned()
    }
    fn release(&self, target: &Target) -> Option<String> {
        self.releases.get(target).cloned()
    }
    fn format(&self, target: &Target) -> Option<String> {
        self.formats.get(target).cloned()
    }
    fn targets(&self) -> Vec<Target> {
        self.marks
            .keys()
            .chain(self.releases.keys())
            .chain(self.formats.keys())
            .cloned()
            .collect()
    }
}

/// The fake as its own conformance fixture.
#[derive(Clone, Copy, Debug, Default)]
pub struct FakeRiskFixture;

impl ConformanceFixture for FakeRiskFixture {
    fn marked(&self) -> Box<dyn RiskSource> {
        Box::new(FakeRisk::sample())
    }
    fn empty(&self) -> Box<dyn RiskSource> {
        Box::new(FakeRisk::empty())
    }
    fn cannot_answer(&self) -> Option<Box<dyn RiskSource>> {
        // The fake has no files to lose: a source that holds nothing is what "cannot answer" looks like from outside.
        Some(Box::new(FakeRisk::empty()))
    }
}
