//! The fake gate: the brake in memory, as the reference that passes every rule.
//!
//! Pattern: Fake (test double) behind [`Gate`](crate::Gate). It holds the state as plain values; a real gate reads it from
//! the module. The order of the checks is the security argument: stop first, excluded second, release third, ask last.

use fs_kernel_decision::{DecideAsync, Deciding, Ruling};

use super::fixture::GateFixture;
use crate::{Allowance, CallAsk, Gate, GuardMode, GuardReason, Refused, Release, person_answer};

/// A gate over a mode and a list of releases.
#[derive(Debug, Clone)]
pub struct FakeGate {
    mode: GuardMode,
    releases: Vec<Release>,
}

impl FakeGate {
    /// A gate in `mode` with `releases`.
    #[must_use]
    pub fn new(mode: GuardMode, releases: &[Release]) -> Self {
        Self {
            mode,
            releases: releases.to_vec(),
        }
    }

    fn ruling(&self, ask: &CallAsk) -> Ruling<Allowance, Refused> {
        if !self.mode.lets_releases_count() {
            return Ruling::No(Refused::of(GuardReason::STOPPED));
        }
        let class = ask.class();
        if class == crate::RiskClass::Excluded {
            return Ruling::No(Refused::of(GuardReason::EXCLUDED));
        }
        let mut here = self
            .releases
            .iter()
            .filter(|r| r.participant() == ask.participant() && r.program() == ask.program())
            .peekable();
        let released = here.clone().any(|r| r.class() == class);
        if released
            && class.releasable()
            && !(ask.sensitivity().asks_every_time() && class == crate::RiskClass::Read)
        {
            return Ruling::Yes(Allowance::ByRelease(class));
        }
        if here.peek().is_none() {
            return Ruling::No(Refused::of(GuardReason::NOT_RELEASED));
        }
        Ruling::NotYet(person_answer())
    }
}

impl DecideAsync<CallAsk> for FakeGate {
    type Yes = Allowance;
    type No = Refused;

    fn decide_async<'a>(&'a self, given: &'a CallAsk) -> Deciding<'a, Allowance, Refused> {
        Box::pin(std::future::ready(self.ruling(given)))
    }
}

/// The fake as its own fixture.
#[derive(Debug, Clone, Copy, Default)]
pub struct FakeGateFixture;

impl GateFixture for FakeGateFixture {
    fn gate(&self, mode: GuardMode, releases: &[Release]) -> Box<dyn Gate> {
        Box::new(FakeGate::new(mode, releases))
    }

    fn unreadable(&self) -> Option<Box<dyn Gate>> {
        // Unreadable state reads as the default mode, which is Stopped, with no releases.
        Some(Box::new(FakeGate::new(GuardMode::default(), &[])))
    }
}
