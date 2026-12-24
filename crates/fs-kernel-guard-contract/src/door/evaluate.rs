//! The reference evaluator: one snapshot, every guard, refuse wins.
//!
//! Pattern: Template Method - a fixed order of reads and checks; synchronous and deterministic behind the registry trait.
//! The door's timed and asynchronous wiring of the door crate is built on this reference evaluator, not here.

use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::task::Poll;

use fs_kernel_decision::Answer;
use fs_kernel_signing::Digest;
use fs_kernel_types::Revision;

use super::{
    ActorFacts, ActorsFloor, BindingLevel, Guard, GuardBody, GuardBounds, GuardFamily, GuardRef,
    GuardRegistry, GuardRegistryAsync, HighWaterMark, MarkReadError, MarkSource, MarkSourceAsync,
    OperatorRef, Passed, Reading, RefusalCode, Refused, RegistryError, Target,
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
    /// This and [`evaluate_async`](Self::evaluate_async) are two SHELLS over the same private steps ([`check_mark`], [`Self::judge`],
    /// [`finish`]): only the reads differ, the order is written once in the order of these calls.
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
        let door = OperatorRef::door();
        let rev = read(&door, || registry.revision())?;
        let count = read(&door, || registry.bound_count(rev))?;
        let digest = read(&door, || registry.digest(rev))?;
        check_mark(mark, rev, count, &digest)?;
        let bound = read(&door, || registry.guards(rev, target))?;
        self.judge(bound, rev, target, facts)?;
        let again = read(&door, || registry.revision())?;
        finish(rev, again, target, facts)
    }

    /// As [`evaluate`](Self::evaluate) over a registry that is asked over a wire: the same steps in the same order, only the reads
    /// are awaited. A deadline of the whole step is the caller's: it wraps this future once.
    ///
    /// # Errors
    /// As [`evaluate`](Self::evaluate).
    pub async fn evaluate_async(
        &self,
        registry: &dyn GuardRegistryAsync,
        facts: &dyn ActorFacts,
        mark: &HighWaterMark,
        target: &Target,
    ) -> Result<Passed, Refused> {
        let door = OperatorRef::door();
        let rev = read_async(&door, || registry.revision_async()).await?;
        let count = read_async(&door, || registry.bound_count_async(rev)).await?;
        let digest = read_async(&door, || registry.digest_async(rev)).await?;
        check_mark(mark, rev, count, &digest)?;
        let bound = read_async(&door, || registry.guards_async(rev, target)).await?;
        self.judge(bound, rev, target, facts)?;
        let again = read_async(&door, || registry.revision_async()).await?;
        finish(rev, again, target, facts)
    }

    /// As [`evaluate`](Self::evaluate), reading the mark FRESH from `marks` first: a read error refuses (`MarkUnreadable`).
    ///
    /// # Errors
    /// As [`evaluate`](Self::evaluate), and `MarkUnreadable`.
    pub fn evaluate_from(
        &self,
        registry: &dyn GuardRegistry,
        facts: &dyn ActorFacts,
        marks: &dyn MarkSource,
        target: &Target,
    ) -> Result<Passed, Refused> {
        let got = catch_unwind(AssertUnwindSafe(|| marks.mark()));
        let mark = settle_mark(got)?;
        self.evaluate(registry, facts, &mark, target)
    }

    /// As [`evaluate_from`](Self::evaluate_from) over the asynchronous registry and source.
    ///
    /// # Errors
    /// As [`evaluate_from`](Self::evaluate_from).
    pub async fn evaluate_from_async(
        &self,
        registry: &dyn GuardRegistryAsync,
        facts: &dyn ActorFacts,
        marks: &dyn MarkSourceAsync,
        target: &Target,
    ) -> Result<Passed, Refused> {
        let got = match catch_unwind(AssertUnwindSafe(|| marks.mark_async())) {
            Ok(reading) => poll_caught(reading).await,
            Err(panic) => Err(panic),
        };
        let mark = settle_mark(got)?;
        self.evaluate_async(registry, facts, &mark, target).await
    }

    /// The pure middle of the step: sort the guards, then the floor, then every guard (refuse wins).
    fn judge(
        &self,
        mut bound: Vec<GuardRef>,
        rev: Revision,
        target: &Target,
        facts: &dyn ActorFacts,
    ) -> Result<(), Refused> {
        bound.sort_by(|a, b| order(a).cmp(&order(b)));
        self.floor_says_yes(rev, target, facts)?;
        bound
            .iter()
            .try_for_each(|guard| self.guard_says_yes(guard, rev, facts))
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

/// The state of the store must EQUAL the mark (pure; shared by both shells).
fn check_mark(
    mark: &HighWaterMark,
    rev: Revision,
    count: u64,
    digest: &Digest,
) -> Result<(), Refused> {
    match mark.differs(rev, count, digest) {
        Some(part) => Err(Refused::vanished(OperatorRef::door(), part)),
        None => Ok(()),
    }
}

/// The end of the step (pure; shared by both shells): the revision read again must be the one the step ran at.
fn finish(
    rev: Revision,
    again: Revision,
    target: &Target,
    facts: &dyn ActorFacts,
) -> Result<Passed, Refused> {
    if again != rev {
        return Err(Refused::new(OperatorRef::door(), RefusalCode::Moved));
    }
    Ok(Passed::new(target.clone(), rev, facts.actor().clone()))
}

/// What a read gave, or that it panicked.
type Caught<T> = std::thread::Result<Result<T, RegistryError>>;

/// A registry read that came back: an error or a panic is a refusal, never "no guard" (shared by both shells).
fn settle<T>(by: &OperatorRef, got: Caught<T>) -> Result<T, Refused> {
    let code = |error| match error {
        RegistryError::TimedOut => RefusalCode::RegistryTimedOut,
        RegistryError::NotReady => RefusalCode::RegistryNotReady,
        _ => RefusalCode::RegistryUnreadable,
    };
    match got {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => Err(Refused::new(by.clone(), code(error))),
        Err(_) => Err(Refused::new(by.clone(), RefusalCode::RegistryUnreadable)),
    }
}

/// A mark read that came back: an error or a panic refuses.
fn settle_mark(
    got: std::thread::Result<Result<HighWaterMark, MarkReadError>>,
) -> Result<HighWaterMark, Refused> {
    match got {
        Ok(Ok(mark)) => Ok(mark),
        Ok(Err(_)) | Err(_) => Err(Refused::new(
            OperatorRef::door(),
            RefusalCode::MarkUnreadable,
        )),
    }
}

/// One synchronous registry read.
fn read<T>(
    by: &OperatorRef,
    read: impl FnOnce() -> Result<T, RegistryError>,
) -> Result<T, Refused> {
    settle(by, catch_unwind(AssertUnwindSafe(read)))
}

/// One awaited registry read: making the future and polling it are both guarded against a panic.
async fn read_async<'a, T>(
    by: &OperatorRef,
    make: impl FnOnce() -> Reading<'a, T>,
) -> Result<T, Refused> {
    let got = match catch_unwind(AssertUnwindSafe(make)) {
        Ok(reading) => poll_caught(reading).await,
        Err(panic) => Err(panic),
    };
    settle(by, got)
}

/// Await `reading`, turning a panic of its poll into an `Err` (the same guard `catch_unwind` gives the sync reads).
async fn poll_caught<T, E>(
    mut reading: Pin<Box<dyn Future<Output = Result<T, E>> + '_>>,
) -> std::thread::Result<Result<T, E>> {
    std::future::poll_fn(move |cx| {
        match catch_unwind(AssertUnwindSafe(|| reading.as_mut().poll(cx))) {
            Ok(Poll::Pending) => Poll::Pending,
            Ok(Poll::Ready(value)) => Poll::Ready(Ok(value)),
            Err(panic) => Poll::Ready(Err(panic)),
        }
    })
    .await
}
