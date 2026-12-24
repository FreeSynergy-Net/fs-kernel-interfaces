//! The in-memory registry, facts and floor the rows of the door run against.
//!
//! Pattern: Fake (a registry with switches for each failure the door must survive).

use std::sync::Mutex;

use fs_kernel_signing::Digest;
use fs_kernel_types::Revision;

use crate::door::{
    GuardRef, GuardRegistry, HighWaterMark, RegistryError, Target, guard_set_digest,
};

/// How the fake registry fails, if it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failing {
    /// It does not fail.
    Not,
    /// Reading the revision fails.
    Revision(RegistryError),
    /// Reading the guards fails.
    Guards(RegistryError),
    /// Reading the count fails.
    Count(RegistryError),
    /// Reading the guards panics.
    Panics,
}

struct State {
    revision: u64,
    count: u64,
    guards: Vec<GuardRef>,
    failing: Failing,
    bump_on_read: bool,
}

/// Pattern: Fake - a registry of bound guards (the same list for every target) with a revision, a count and a failure switch.
pub struct FakeRegistry {
    state: Mutex<State>,
}

impl FakeRegistry {
    /// A registry at `revision` holding `guards` (the count is their number).
    #[must_use]
    pub fn at(revision: u64, guards: Vec<GuardRef>) -> Self {
        let count = guards.len() as u64;
        Self {
            state: Mutex::new(State {
                revision,
                count,
                guards,
                failing: Failing::Not,
                bump_on_read: false,
            }),
        }
    }

    fn with<T>(&self, f: impl FnOnce(&mut State) -> T) -> T {
        f(&mut self.state.lock().expect("the fake registry lock"))
    }

    /// The revision as it is now, for a caller that acts after the step.
    #[must_use]
    pub fn revision_now(&self) -> Revision {
        self.with(|s| Revision::read(s.revision))
    }

    /// One more guard bound: the revision and the count rise.
    pub fn bind(&self, guard: GuardRef) {
        self.with(|s| {
            s.guards.push(guard);
            s.revision += 1;
            s.count += 1;
        });
    }

    /// A write by somebody else: the revision rises.
    pub fn write(&self) {
        self.with(|s| s.revision += 1);
    }

    /// The registry fails like `failing`.
    pub fn fail(&self, failing: Failing) {
        self.with(|s| s.failing = failing);
    }

    /// The guards were read by the step; then a write by somebody else raises the revision (a revoke between two filters).
    pub fn write_after_guards_are_read(&self) {
        self.with(|s| s.bump_on_read = true);
    }

    /// A guard deleted behind the module's back: no revision change.
    pub fn delete_silently(&self, at: usize) {
        self.with(|s| {
            s.guards.remove(at);
            s.count -= 1;
        });
    }

    /// A guard swapped behind the module's back (same count, no revision change).
    pub fn swap_silently(&self, at: usize, guard: GuardRef) {
        self.with(|s| s.guards[at] = guard);
    }

    /// The human-only command removes a guard: the revision rises, the count falls, and the caller's mark is written with it
    /// (returned here).
    pub fn remove_by_command(&self, at: usize) -> HighWaterMark {
        self.with(|s| {
            s.guards.remove(at);
            s.count -= 1;
            s.revision += 1;
        });
        self.mark()
    }

    /// The mark as the human-only command would have written it for the state now.
    #[must_use]
    pub fn mark(&self) -> HighWaterMark {
        self.with(|s| {
            HighWaterMark::new(
                Revision::read(s.revision),
                s.count,
                guard_set_digest(&s.guards),
            )
        })
    }
}

impl GuardRegistry for FakeRegistry {
    fn revision(&self) -> Result<Revision, RegistryError> {
        self.with(|s| match s.failing {
            Failing::Revision(error) => Err(error),
            _ => Ok(Revision::read(s.revision)),
        })
    }

    fn bound_count(&self, _: Revision) -> Result<u64, RegistryError> {
        self.with(|s| match s.failing {
            Failing::Count(error) => Err(error),
            _ => Ok(s.count),
        })
    }

    fn digest(&self, _: Revision) -> Result<Digest, RegistryError> {
        self.with(|s| Ok(guard_set_digest(&s.guards)))
    }

    fn guards(&self, _: Revision, _: &Target) -> Result<Vec<GuardRef>, RegistryError> {
        let read = self.with(|s| match s.failing {
            Failing::Guards(error) => Err(error),
            Failing::Panics => panic!("the fake registry panics on purpose"),
            _ => Ok(s.guards.clone()),
        });
        self.with(|s| {
            if s.bump_on_read {
                s.revision += 1;
            }
        });
        read
    }
}

pub use super::fakes_actor::{FakeFacts, FakeFloor, FakeMarkSource};
