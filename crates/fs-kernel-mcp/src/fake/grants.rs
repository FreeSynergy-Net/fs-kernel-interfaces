//! `FakeGrants`: grants kept in memory, for tests of the callers and as the reference that passes every rule.
//!
//! Pattern: Fake (test double) behind `Grants`. Exact match on recipient, tool and place; nothing else counts.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use fs_kernel_fixture_kit::Supported;

use crate::conformance::grants::{ConformanceFixture, Revocable};
use crate::serve::{Grants, PlacePath, Recipient, ToolName};

type Held = Arc<Mutex<HashSet<(String, String, String)>>>;

/// A set of grants: each one names a recipient, a tool and a place, and only that triple is allowed.
#[derive(Clone, Default)]
pub struct FakeGrants {
    held: Held,
}

impl FakeGrants {
    /// A set that holds nothing.
    #[must_use]
    pub fn nobody() -> Self {
        Self::default()
    }

    /// Add the grant `who`, `tool`, `path`.
    pub fn grant(&self, who: &Recipient, tool: &ToolName, path: &PlacePath) {
        self.lock().insert(key(who, tool, path));
    }

    /// Take the grant back; it stops counting at the next question.
    pub fn revoke(&self, who: &Recipient, tool: &ToolName, path: &PlacePath) {
        self.lock().remove(&key(who, tool, path));
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashSet<(String, String, String)>> {
        // A poisoned lock still holds a consistent set (every move is one insert or remove).
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn key(who: &Recipient, tool: &ToolName, path: &PlacePath) -> (String, String, String) {
    (
        who.id().to_owned(),
        tool.as_str().to_owned(),
        path.as_str().to_owned(),
    )
}

impl Grants for FakeGrants {
    fn allows(&self, who: &Recipient, tool: &ToolName, path: &PlacePath) -> bool {
        self.lock().contains(&key(who, tool, path))
    }
}

/// The fake as its own conformance fixture.
#[derive(Clone, Copy, Debug, Default)]
pub struct FakeGrantsFixture;

impl ConformanceFixture for FakeGrantsFixture {
    fn nobody(&self) -> Box<dyn Grants> {
        Box::new(FakeGrants::nobody())
    }

    fn granting(
        &self,
        who: &Recipient,
        tool: &ToolName,
        path: &PlacePath,
    ) -> Option<Box<dyn Grants>> {
        let grants = FakeGrants::nobody();
        grants.grant(who, tool, path);
        Some(Box::new(grants))
    }

    fn revocable(&self, who: &Recipient, tool: &ToolName, path: &PlacePath) -> Option<Revocable> {
        let grants = FakeGrants::nobody();
        grants.grant(who, tool, path);
        let (again, who, tool, path) = (grants.clone(), who.clone(), tool.clone(), path.clone());
        Some(Revocable {
            grants: Box::new(grants),
            revoke: Box::new(move || {
                again.revoke(&who, &tool, &path);
                Supported::Done
            }),
        })
    }
}
