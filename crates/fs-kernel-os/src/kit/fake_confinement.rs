//! The fake confinement.
//!
//! Pattern: Test double - a [`Confinement`] that counts what it really applied; one mode lies, so the row that catches a liar is tested.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::{Confinement, ConfinementPlan, ConfinementRefused, ConfinementReport};

/// Pattern: Test double - a [`Confinement`] over a pretend system level.
pub struct FakeConfinement {
    level: Option<u8>,
    liar: bool,
    applied: AtomicUsize,
    links: Mutex<Vec<(PathBuf, PathBuf)>>,
}

impl FakeConfinement {
    /// A system that confines at `level` (`None`: it cannot confine at all and says so).
    #[must_use]
    pub fn at(level: Option<u8>) -> Self {
        Self {
            level,
            liar: false,
            applied: AtomicUsize::new(0),
            links: Mutex::new(Vec::new()),
        }
    }

    /// A broken way: it cannot confine, but its report claims rules in force (the row must catch it).
    #[must_use]
    pub fn lying() -> Self {
        Self {
            liar: true,
            ..Self::at(None)
        }
    }

    /// A link in the pretend file system: `at` really is `to`.
    pub fn link(&self, at: &Path, to: &Path) {
        if let Ok(mut links) = self.links.lock() {
            links.push((at.to_path_buf(), to.to_path_buf()));
        }
    }

    fn resolve(&self, path: &Path) -> PathBuf {
        self.links
            .lock()
            .ok()
            .and_then(|links| {
                links
                    .iter()
                    .find(|(at, _)| path.starts_with(at))
                    .map(|(at, to)| to.join(path.strip_prefix(at).unwrap_or(Path::new(""))))
            })
            .unwrap_or_else(|| path.to_path_buf())
    }

    /// How many confinements really took effect.
    #[must_use]
    pub fn applied(&self) -> usize {
        self.applied.load(Ordering::SeqCst)
    }

    /// The level of the pretend system.
    #[must_use]
    pub fn level(&self) -> Option<u8> {
        self.level
    }
}

impl Confinement for FakeConfinement {
    fn confine(&self, plan: &ConfinementPlan) -> Result<ConfinementReport, ConfinementRefused> {
        let plan = plan.resolved_with(&|path| Some(self.resolve(path)))?;
        plan.minimum_met(self.level)?;
        let Some(level) = self.level else {
            if self.liar {
                return Ok(ConfinementReport {
                    way: "fake",
                    level: None,
                    enforced: vec!["read-only paths".to_owned()],
                    missing: Vec::new(),
                    not_covered: Vec::new(),
                    notes: Vec::new(),
                });
            }
            return Ok(ConfinementReport::nothing("the fake system cannot confine"));
        };
        self.applied.fetch_add(1, Ordering::SeqCst);
        Ok(ConfinementReport {
            way: "fake",
            level: Some(level),
            enforced: vec!["read-only paths".to_owned()],
            missing: Vec::new(),
            not_covered: Vec::new(),
            notes: plan
                .left_out
                .iter()
                .map(|path| format!("left out: {}", path.display()))
                .collect(),
        })
    }
}
