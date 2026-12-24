//! The reference evaluator: one snapshot, every guard, refuse wins.
//!
//! Pattern: Template Method - a fixed order of reads and checks; synchronous and deterministic behind the registry trait.
//! The door's timed and asynchronous wiring of the door crate is built on this reference evaluator, not here.

use std::panic::{AssertUnwindSafe, catch_unwind};

use fs_kernel_decision::Answer;
use fs_kernel_types::Revision;

use super::{
    ActorFacts, ActorsFloor, BindingLevel, Guard, GuardBody, GuardBounds, GuardFamily, GuardRef,
    GuardRegistry, HighWaterMark, OperatorRef, Passed, RefusalCode, Refused, RegistryError, Target,
};

/// Pattern: Template Method - the contract's REFERENCE evaluator (the door crate's own wiring builds on it) over context-free inputs: a target, the facts of one actor, one registry snapshot,
/// the caller's [`HighWaterMark`] and the compiled [`ActorsFloor`].
///
/// The floor is handed in at construction and there is no other constructor: an evaluator without a floor cannot be built.
pub struct Evaluator {
    floor: Box<dyn ActorsFloor>,
    bounds: GuardBounds,
}

impl Evaluator {
    /// A step with `floor` and the default bounds for stored trees.
    #[must_use]
    pub fn new(floor: Box<dyn ActorsFloor>) -> Self {
        Self {
            floor,
            bounds: GuardBounds::default(),
        }
    }

    /// The same step with `bounds` for the stored trees it loads.
    #[must_use]
    pub fn with_bounds(self, bounds: GuardBounds) -> Self {
        Self { bounds, ..self }
    }

    /// Whether `facts.actor()` may act on `target`: ONE revision is read first and every guard, the floor and every fact are read
    /// at it; the order is the floor, then every bound guard (all levels, AND-ed, refuse wins). The registry revision is read
    /// again at the end: if it moved, the step refuses (`Moved`) instead of passing on a mix of two states.
    ///
    /// # Errors
    /// [`Refused`] naming the operator and a [`RefusalCode`]: a registry error, a state (revision, count, digest) that does not EQUAL `mark`, the floor, any
    /// guard that says no, is open, is unknown, is malformed, panics or cannot read its facts, or a moved revision.
    pub fn evaluate(
        &self,
        registry: &dyn GuardRegistry,
        facts: &dyn ActorFacts,
        mark: &HighWaterMark,
        target: &Target,
    ) -> Result<Passed, Refused> {
        let door = OperatorRef::door;
        let rev = read(&door(), || registry.revision())?;
        let count = read(&door(), || registry.bound_count(rev))?;
        let digest = read(&door(), || registry.digest(rev))?;
        if let Some(part) = mark.differs(rev, count, &digest) {
            return Err(Refused::vanished(door(), part));
        }
        let mut bound = read(&door(), || registry.guards(rev, target))?;
        bound.sort_by(|a, b| order(a).cmp(&order(b)));

        self.floor_says_yes(rev, target, facts)?;
        for guard in &bound {
            self.guard_says_yes(guard, rev, facts)?;
        }
        if read(&door(), || registry.revision())? != rev {
            return Err(Refused::new(door(), RefusalCode::Moved));
        }
        Ok(Passed::new(target.clone(), rev, facts.actor().clone()))
    }

    fn floor_says_yes(
        &self,
        rev: Revision,
        target: &Target,
        facts: &dyn ActorFacts,
    ) -> Result<(), Refused> {
        let by = self.floor.operator();
        let said = catch_unwind(AssertUnwindSafe(|| {
            self.floor.judge(rev, target, facts.actor())
        }));
        match said {
            Ok(Ok(Answer::Yes)) => Ok(()),
            Ok(Ok(_)) => Err(Refused::new(by.clone(), RefusalCode::FloorRefused)),
            Ok(Err(_)) | Err(_) => Err(Refused::new(by.clone(), RefusalCode::GuardFailed)),
        }
    }

    fn guard_says_yes(
        &self,
        bound: &GuardRef,
        rev: Revision,
        facts: &dyn ActorFacts,
    ) -> Result<(), Refused> {
        let by = bound.operator();
        let refuse = |code| Err(Refused::new(by.clone(), code));
        let loaded;
        let guard = match bound.body() {
            GuardBody::Tree(guard) if guard.fits(&self.bounds) => guard,
            GuardBody::Tree(_) => return refuse(RefusalCode::GuardMalformed),
            GuardBody::Stored(stored) => match Guard::from_stored(stored, &self.bounds) {
                Ok(guard) => {
                    loaded = guard;
                    &loaded
                }
                Err(_) => return refuse(RefusalCode::GuardMalformed),
            },
            GuardBody::UnknownKind => return refuse(RefusalCode::UnknownKind),
        };
        match catch_unwind(AssertUnwindSafe(|| guard.judge(rev, facts))) {
            Ok(Ok(Answer::Yes)) => Ok(()),
            Ok(Ok(Answer::No)) => refuse(RefusalCode::Refused),
            Ok(Ok(Answer::Open)) => refuse(RefusalCode::Open),
            Ok(Err(_)) | Err(_) => refuse(RefusalCode::GuardFailed),
        }
    }
}

/// The sort key of a bound guard: family order, kind name, instance id (then the level, so equal operators are stable).
fn order(bound: &GuardRef) -> (GuardFamily, &OperatorRef, BindingLevel) {
    (bound.family(), bound.operator(), bound.level())
}

/// One registry read: an error or a panic is a refusal, never "no guard".
fn read<T>(
    by: &OperatorRef,
    read: impl FnOnce() -> Result<T, RegistryError>,
) -> Result<T, Refused> {
    let code = |error| match error {
        RegistryError::TimedOut => RefusalCode::RegistryTimedOut,
        RegistryError::NotReady => RefusalCode::RegistryNotReady,
        _ => RefusalCode::RegistryUnreadable,
    };
    match catch_unwind(AssertUnwindSafe(read)) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(Refused::new(by.clone(), code(error))),
        Err(_) => Err(Refused::new(by.clone(), RefusalCode::RegistryUnreadable)),
    }
}
