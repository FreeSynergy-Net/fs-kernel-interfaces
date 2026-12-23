//! A kind with its parents merged in.
//!
//! Pattern: Result Object - what a kind is once its parents are asked; built by the library, read by everybody.

use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use fs_kernel_decision::Answer;
use fs_kernel_types::contract_name::CommandKey;

use crate::ruling::collected;
use crate::{
    AbilityKey, ActorFacts, ActorKindKey, As2Actor, HomeKey, KindRule, KindRuling, Step, TrackKey,
    Warnings,
};

/// Pattern: Result Object - one kind as the graph answers for it. The builder takes what the library has merged; it
/// merges nothing itself.
#[derive(Clone)]
pub struct ResolvedKind {
    key: ActorKindKey,
    ancestors: Vec<ActorKindKey>,
    home: Option<HomeKey>,
    as2: Option<As2Actor>,
    granted: BTreeSet<AbilityKey>,
    never: BTreeSet<AbilityKey>,
    tracks: BTreeSet<TrackKey>,
    rules: Vec<Arc<dyn KindRule>>,
}

impl ResolvedKind {
    /// The kind `key` with nothing in it yet.
    #[must_use]
    pub fn of(key: ActorKindKey) -> Self {
        Self {
            key,
            ancestors: Vec::new(),
            home: None,
            as2: None,
            granted: BTreeSet::new(),
            never: BTreeSet::new(),
            tracks: BTreeSet::new(),
            rules: Vec::new(),
        }
    }

    /// Every kind it is a kind of, each once.
    #[must_use]
    pub fn descending_from(mut self, ancestors: impl IntoIterator<Item = ActorKindKey>) -> Self {
        self.ancestors.extend(ancestors);
        self
    }

    /// The home module.
    #[must_use]
    pub fn at_home(mut self, home: HomeKey) -> Self {
        self.home = Some(home);
        self
    }

    /// The `ActivityStreams` 2.0 type.
    #[must_use]
    pub fn shown_as(mut self, as2: As2Actor) -> Self {
        self.as2 = Some(as2);
        self
    }

    /// Abilities granted.
    #[must_use]
    pub fn granting(mut self, abilities: impl IntoIterator<Item = AbilityKey>) -> Self {
        self.granted.extend(abilities);
        self
    }

    /// Abilities never had.
    #[must_use]
    pub fn never_having(mut self, abilities: impl IntoIterator<Item = AbilityKey>) -> Self {
        self.never.extend(abilities);
        self
    }

    /// State tracks.
    #[must_use]
    pub fn on_tracks(mut self, tracks: impl IntoIterator<Item = TrackKey>) -> Self {
        self.tracks.extend(tracks);
        self
    }

    /// Rules, of the kind and of its parents.
    #[must_use]
    pub fn ruled_by(mut self, rules: impl IntoIterator<Item = Arc<dyn KindRule>>) -> Self {
        self.rules.extend(rules);
        self
    }

    /// The key of the kind.
    #[must_use]
    pub fn key(&self) -> &ActorKindKey {
        &self.key
    }

    /// Every kind it is a kind of.
    #[must_use]
    pub fn ancestors(&self) -> &[ActorKindKey] {
        &self.ancestors
    }

    /// The home module; `None` for a kind no actor lives as (the top kind).
    #[must_use]
    pub fn home(&self) -> Option<HomeKey> {
        self.home.clone()
    }

    /// The `ActivityStreams` 2.0 type.
    #[must_use]
    pub fn as2_type(&self) -> Option<As2Actor> {
        self.as2
    }

    /// Whether actors of this kind have `ability`: yes only when granted and not also refused (fail closed).
    #[must_use]
    pub fn has(&self, ability: &AbilityKey) -> Answer {
        answer(self.granted.contains(ability) && !self.never.contains(ability))
    }

    /// Whether an actor of this kind may hold a state on `track`.
    #[must_use]
    pub fn holds_track(&self, track: &TrackKey) -> Answer {
        answer(self.tracks.contains(track))
    }

    /// What the kind says to `step` for this actor: every rule of the kind and its parents for that command is asked,
    /// and a child never relaxes one. Every no is kept, never only the first. No rule: a plain yes.
    pub fn try_step(&self, actor: &dyn ActorFacts, step: &Step) -> KindRuling {
        self.rules_for(step.command())
            .map(|rule| rule.check(actor, step))
            .fold(KindRuling::Yes(Warnings::default()), collected)
    }

    /// The abilities never had, for the checks of this crate.
    #[cfg(feature = "conformance")]
    pub(crate) fn never(&self) -> impl Iterator<Item = &AbilityKey> {
        self.never.iter()
    }

    /// The abilities granted, for the checks of this crate.
    pub(crate) fn granted(&self) -> impl Iterator<Item = &AbilityKey> {
        self.granted.iter()
    }

    /// The rules that speak about `command`.
    pub(crate) fn rules_for<'a>(
        &'a self,
        command: &'a CommandKey,
    ) -> impl Iterator<Item = &'a dyn KindRule> {
        self.rules
            .iter()
            .map(|rule| &**rule)
            .filter(move |rule| rule.command() == command)
    }
}

/// Yes or no, for a question about a known kind; `Open` is said only where the kind is unknown.
fn answer(holds: bool) -> Answer {
    if holds { Answer::Yes } else { Answer::No }
}

impl fmt::Debug for ResolvedKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResolvedKind")
            .field("key", &self.key)
            .field("ancestors", &self.ancestors)
            .field("home", &self.home)
            .field("as2", &self.as2)
            .field("granted", &self.granted)
            .field("never", &self.never)
            .field("tracks", &self.tracks)
            .finish_non_exhaustive()
    }
}
