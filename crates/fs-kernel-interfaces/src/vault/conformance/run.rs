//! The run of every row.
//!
//! Pattern: Template Method - a fixed list of row groups, each against a fresh vault of the fixture.

use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

use fs_kernel_decision::{Decide, Needed, Pending, Ruling};
use fs_kernel_types::Utc;
use fs_kernel_types::contract_name::ProviderName;

use fs_kernel_types::CheckedName;

use super::fixture::{OpenVault, Report, VaultFixture};
use super::world::standard_world;
use super::{rows_host, rows_input, rows_service, rows_values};
use crate::object::ProfileRef;
use crate::vault::{
    AccessKinds, Granted, HostParts, RunAsk, RunPermits, StampClock, VaultAccess, VaultDenied,
    VaultSettings,
};

/// Pattern: Strategy - a clock that stands still, so the age of a stamp is exact.
pub(super) struct FixedClock(pub Utc);

impl StampClock for FixedClock {
    fn now(&self) -> Utc {
        self.0
    }
}

/// Pattern: Specification - a permit profile with one line (or none); `unreadable` is a store that cannot read its profile.
pub(super) struct Permit {
    line: Option<(ProfileRef, ProviderName)>,
    unreadable: bool,
}

impl Permit {
    pub(super) fn unreadable() -> Self {
        Self {
            line: None,
            unreadable: true,
        }
    }
}

impl Decide<RunAsk<'_>> for Permit {
    type Yes = Granted;
    type No = VaultDenied;

    fn decide(&self, ask: &RunAsk<'_>) -> Ruling<Granted, VaultDenied> {
        if self.unreadable {
            return Ruling::NotYet(Pending::missing(Needed::unreadable()));
        }
        match &self.line {
            Some((run, runner)) if run == ask.run && runner == ask.runner => {
                Ruling::Yes(Granted::by_rules())
            }
            _ => Ruling::No(VaultDenied::no_access()),
        }
    }
}

/// The time the rows call "now".
pub(super) fn now() -> Utc {
    Utc::from_millis(1_800_000_000_000)
}

/// One fresh vault of the fixture and what a row needs to reach it.
pub(super) struct Env<'a> {
    pub fixture: &'a dyn VaultFixture,
    pub open: OpenVault,
    kinds: AccessKinds,
}

impl<'a> Env<'a> {
    pub fn new(fixture: &'a dyn VaultFixture) -> Self {
        Self {
            open: fixture.open(&standard_world()),
            fixture,
            kinds: AccessKinds::standard(VaultSettings::standard()),
        }
    }

    /// The access of a NEW connection for the spec; the refusal of the parse or of `introduce` is the `Err`.
    pub async fn access(
        &self,
        kind: &str,
        package: &str,
        part: &str,
    ) -> Result<Rc<dyn VaultAccess>, VaultDenied> {
        let parsed = self.kinds.parse_spec(kind, package, part)?;
        let root = (self.open.new_connection)();
        root.introduce(parsed).await
    }

    /// The host decorator around that access, for `runner`, with `permit` and the standard window.
    pub fn host(
        &self,
        inner: Rc<dyn VaultAccess>,
        runner: &str,
        permit: Option<(ProfileRef, ProviderName)>,
    ) -> Rc<dyn VaultAccess> {
        self.host_with(
            inner,
            runner,
            Rc::new(Permit {
                line: permit,
                unreadable: false,
            }),
        )
    }

    /// The same with any permit store.
    pub fn host_with(
        &self,
        inner: Rc<dyn VaultAccess>,
        runner: &str,
        permits: Rc<dyn RunPermits>,
    ) -> Rc<dyn VaultAccess> {
        let parts = HostParts {
            runner: ProviderName::parse(runner).expect("a provider"),
            permits,
            window: VaultSettings::standard().window(),
            clock: Rc::new(FixedClock(now())),
        };
        self.fixture.host(inner, parts)
    }
}

/// Runs `fut`; a panic is a failure of `rule` and gives `None`.
pub(super) fn attempt<T>(
    report: &mut Report,
    rule: &str,
    fut: impl Future<Output = T>,
) -> Option<T> {
    let got = catch_unwind(AssertUnwindSafe(|| futures::executor::block_on(fut)));
    if got.is_err() {
        report.fail(rule, Some("the object under test panicked"));
    }
    got.ok()
}

/// Whether `Err(reason)` is the refusal `reason` (and never a yes).
pub(super) fn refused<T>(
    got: Option<Result<T, VaultDenied>>,
    reason: crate::vault::VaultReason,
) -> bool {
    got.is_some_and(|r| r.err().is_some_and(|d| d.reason() == reason))
}

/// Every row of the kit against `fixture`. See the module doc for what a green run does not show.
#[must_use]
pub fn run_vault_access_conformance(fixture: &dyn VaultFixture) -> Report {
    let mut report = Report::default();
    rows_service::run(fixture, &mut report);
    rows_host::run(fixture, &mut report);
    rows_values::run(fixture, &mut report);
    rows_input::run(fixture, &mut report);
    report
}
