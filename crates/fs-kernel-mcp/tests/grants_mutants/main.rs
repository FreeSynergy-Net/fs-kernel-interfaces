//! Mutants of the fake: grants with ONE rule broken must make the conformance rules red.
//!
//! Pattern: Decorator (an object around the fake that breaks one thing) + Strategy (each mutant is a `Fault`).
//! Red when the rules stop noticing a broken rule.
#![cfg(all(feature = "conformance", feature = "generated"))]

use std::cell::RefCell;
use std::collections::HashMap;

use fs_kernel_fixture_kit::Supported;
use fs_kernel_mcp::conformance::grants::{ConformanceFixture, Revocable, run_conformance};
use fs_kernel_mcp::fake::{FakeGrants, FakeGrantsFixture};
use fs_kernel_mcp::serve::{Grants, PlacePath, Recipient, ToolName};

/// The ways to break the grants, each with the rule that must catch it.
#[derive(Clone, Copy, Debug)]
enum Fault {
    AllowAll,
    IgnoresRecipient,
    IgnoresTool,
    IgnoresPath,
    PrefixOfPlace,
    FoldsCase,
    TrimsSlashes,
    StripsTrailingSeparators,
    FoldsLookalikes,
    LongTextAllowed,
    PanicsOnStar,
    CoversInside,
    AnswerIsCached,
    RevocationIgnored,
    SharedAcrossSets,
}

fn caught_by(fault: Fault) -> &'static str {
    match fault {
        Fault::AllowAll | Fault::PanicsOnStar => "grants: nothing is allowed by default",
        Fault::IgnoresRecipient => "grants: another recipient is not allowed",
        Fault::IgnoresTool
        | Fault::FoldsCase
        | Fault::StripsTrailingSeparators
        | Fault::LongTextAllowed => "grants: another tool is not allowed",
        Fault::IgnoresPath
        | Fault::PrefixOfPlace
        | Fault::TrimsSlashes
        | Fault::FoldsLookalikes => "grants: another place is not allowed",
        Fault::CoversInside => {
            "grants: a grant for a place is no grant for the places inside it or around it"
        }
        Fault::AnswerIsCached | Fault::RevocationIgnored => "grants: a revoked grant never allows",
        Fault::SharedAcrossSets => "grants: a grant is held by its object only",
    }
}

const ALL: [Fault; 15] = [
    Fault::AllowAll,
    Fault::IgnoresRecipient,
    Fault::IgnoresTool,
    Fault::IgnoresPath,
    Fault::PrefixOfPlace,
    Fault::FoldsCase,
    Fault::TrimsSlashes,
    Fault::StripsTrailingSeparators,
    Fault::FoldsLookalikes,
    Fault::LongTextAllowed,
    Fault::PanicsOnStar,
    Fault::CoversInside,
    Fault::AnswerIsCached,
    Fault::RevocationIgnored,
    Fault::SharedAcrossSets,
];

mod broken;
use broken::Broken;

/// The fake, with its grants broken the way `fault` says.
struct Mutant(Fault);

impl ConformanceFixture for Mutant {
    fn nobody(&self) -> Box<dyn Grants> {
        Box::new(Broken::new(self.0, FakeGrants::nobody()))
    }
    fn granting(
        &self,
        who: &Recipient,
        tool: &ToolName,
        path: &PlacePath,
    ) -> Option<Box<dyn Grants>> {
        let inner = FakeGrants::nobody();
        inner.grant(who, tool, path);
        Some(Box::new(Broken::new(self.0, inner)))
    }
    fn revocable(&self, who: &Recipient, tool: &ToolName, path: &PlacePath) -> Option<Revocable> {
        let inner = FakeGrants::nobody();
        inner.grant(who, tool, path);
        let (again, who, tool, path) = (inner.clone(), who.clone(), tool.clone(), path.clone());
        let fault = self.0;
        Some(Revocable {
            grants: Box::new(Broken::new(fault, inner)),
            revoke: Box::new(move || {
                if !matches!(fault, Fault::RevocationIgnored) {
                    again.revoke(&who, &tool, &path);
                }
                Supported::Done
            }),
        })
    }
}

#[test]
fn every_mutant_is_caught_by_its_named_rule() {
    let clean = run_conformance(&FakeGrantsFixture);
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

thread_local! {
    pub(crate) static SHARED: RefCell<HashMap<(String, String, String), bool>> = RefCell::new(HashMap::new());
}
