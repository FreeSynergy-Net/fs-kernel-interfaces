//! What is known about one actor.
//!
//! Pattern: Adapter port - the home module answers for its actor, read-only.

use fs_kernel_types::{Date, Whole};

use crate::{ActorKindKey, StateKey, TrackKey};

/// Pattern: Adapter port - what the home module tells a rule about one actor (read-only).
pub trait ActorFacts: Send + Sync {
    /// The kind of the actor.
    fn kind(&self) -> &ActorKindKey;

    /// The states it holds now, at most one per track.
    fn states(&self) -> &[StateHeld];

    /// How many members it has; `None` when it has none to count or the home does not know.
    fn member_count(&self) -> Option<MemberCount>;
}

/// Pattern: Value Object - a number of members.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MemberCount(Whole);

impl MemberCount {
    /// `count` members.
    #[must_use]
    pub fn of(count: Whole) -> Self {
        Self(count)
    }

    /// The number.
    #[must_use]
    pub fn whole(self) -> Whole {
        self.0
    }
}

/// Pattern: Value Object - one state an actor holds: which, on which track, since when, and under which version of the
/// package that defines it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateHeld {
    track: TrackKey,
    state: StateKey,
    since: Date,
    under: semver::Version,
}

impl StateHeld {
    /// The actor holds `state` of `track` since `since`, entered under the package version `under`.
    #[must_use]
    pub fn new(track: TrackKey, state: StateKey, since: Date, under: semver::Version) -> Self {
        Self {
            track,
            state,
            since,
            under,
        }
    }

    /// The track.
    #[must_use]
    pub fn track(&self) -> &TrackKey {
        &self.track
    }

    /// The state.
    #[must_use]
    pub fn state(&self) -> &StateKey {
        &self.state
    }

    /// Since when.
    #[must_use]
    pub fn since(&self) -> &Date {
        &self.since
    }

    /// The version of the package it was entered under.
    #[must_use]
    pub fn under(&self) -> &semver::Version {
        &self.under
    }
}
