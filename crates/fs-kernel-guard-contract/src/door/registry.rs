//! The registry of bound guards, as the door reads it.
//!
//! Pattern: Repository behind a trait - the kernel never depends on the module that stores the guards.

use std::future::Future;
use std::pin::Pin;

use fs_kernel_signing::Digest;
use fs_kernel_types::Revision;

use super::{Guard, OperatorRef, StoredTree, Target};

/// Why the registry could not be read. Every one is a refusal at the door (fail closed).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// The store cannot be read.
    Unreadable,
    /// The store did not answer in time.
    TimedOut,
    /// The module behind the registry is down or not started ("guard registry not ready").
    NotReady,
}

/// The family of a guard; the order of the declaration is the order guards are evaluated in.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GuardFamily {
    /// A guard about who acts (`fs-operators-guard-actors`).
    Actors,
    /// A guard about formats (`fs-operators-guard-formats`).
    Formats,
    /// A guard of the kernel (`fs-operators-guard-kernel`).
    Kernel,
}

/// At which level a guard is bound. All levels apply and are AND-ed: a narrower binding never loosens a wider one.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BindingLevel {
    /// Bound to a capability.
    Capability,
    /// Bound to a kind.
    Kind,
    /// Bound to one object.
    Object,
}

/// What a bound guard is, as the registry hands it over.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardBody {
    /// A guard that was made by the one validator.
    Tree(Guard),
    /// A stored tree not checked yet: the door checks it at load; a NOT or a bad tree refuses the target.
    Stored(StoredTree),
    /// A guard of a kind this build does not know: refused.
    UnknownKind,
}

/// Pattern: Value Object - one bound guard: which operator it is, its family, the level of the binding and its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardRef {
    operator: OperatorRef,
    family: GuardFamily,
    level: BindingLevel,
    body: GuardBody,
}

impl GuardRef {
    /// A bound guard.
    #[must_use]
    pub fn new(
        operator: OperatorRef,
        family: GuardFamily,
        level: BindingLevel,
        body: GuardBody,
    ) -> Self {
        Self {
            operator,
            family,
            level,
            body,
        }
    }

    /// The operator.
    #[must_use]
    pub fn operator(&self) -> &OperatorRef {
        &self.operator
    }

    /// The family.
    #[must_use]
    pub fn family(&self) -> GuardFamily {
        self.family
    }

    /// The level of the binding.
    #[must_use]
    pub fn level(&self) -> BindingLevel {
        self.level
    }

    /// The body.
    #[must_use]
    pub fn body(&self) -> &GuardBody {
        &self.body
    }
}

/// Pattern: Repository - the bound guards, read at ONE revision. `revision`, the count of bound guards and the digest of the
/// set change only with the human-only command, which writes the caller's mark in the same act. `Ok(empty)` from [`guards`](Self::guards) means "no extra guard for
/// this target" and nothing else: every `Err` is a refusal. The returned list is sorted by family order, kind name, instance id
/// (the door sorts again, so a registry that forgets cannot change the outcome).
pub trait GuardRegistry: Send + Sync {
    /// The current revision.
    ///
    /// # Errors
    /// [`RegistryError`]: the door refuses.
    fn revision(&self) -> Result<Revision, RegistryError>;

    /// How many guards are bound in all, at `rev`.
    ///
    /// # Errors
    /// [`RegistryError`]: the door refuses.
    fn bound_count(&self, rev: Revision) -> Result<u64, RegistryError>;

    /// The digest of the whole bound guard set at `rev` ([`guard_set_digest`](super::guard_set_digest)). CONTRACT: it is computed
    /// from the bound rows at EVERY read, never stored or cached (a stored digest column would survive a row swap).
    ///
    /// # Errors
    /// [`RegistryError`]: the door refuses.
    fn digest(&self, rev: Revision) -> Result<Digest, RegistryError>;

    /// Every guard bound to `target` at any level, at `rev`.
    ///
    /// # Errors
    /// [`RegistryError`]: the door refuses.
    fn guards(&self, rev: Revision, target: &Target) -> Result<Vec<GuardRef>, RegistryError>;
}

/// A borrowed registry is the registry: a caller (the kit, a door) lends it instead of giving it away.
impl<T: GuardRegistry + ?Sized> GuardRegistry for &T {
    fn revision(&self) -> Result<Revision, RegistryError> {
        (**self).revision()
    }

    fn bound_count(&self, rev: Revision) -> Result<u64, RegistryError> {
        (**self).bound_count(rev)
    }

    fn digest(&self, rev: Revision) -> Result<Digest, RegistryError> {
        (**self).digest(rev)
    }

    fn guards(&self, rev: Revision, target: &Target) -> Result<Vec<GuardRef>, RegistryError> {
        (**self).guards(rev, target)
    }
}

/// The reading that is on its way: a boxed local future (no `Send`, no runtime), as `Deciding` of the decision standard.
pub type Reading<'a, T> = Pin<Box<dyn Future<Output = Result<T, RegistryError>> + 'a>>;

/// Pattern: Repository (asynchronous kind) - the registry of a module that must be asked over a wire.
pub trait GuardRegistryAsync: Send + Sync {
    /// As [`GuardRegistry::revision`].
    fn revision_async(&self) -> Reading<'_, Revision>;

    /// As [`GuardRegistry::bound_count`].
    fn bound_count_async(&self, rev: Revision) -> Reading<'_, u64>;

    /// As [`GuardRegistry::digest`], with the same contract: computed from the bound rows at every read, never stored or cached.
    fn digest_async(&self, rev: Revision) -> Reading<'_, Digest>;

    /// As [`GuardRegistry::guards`].
    fn guards_async<'a>(&'a self, rev: Revision, target: &'a Target) -> Reading<'a, Vec<GuardRef>>;
}

/// Pattern: Adapter - a synchronous registry where an asynchronous one is wanted.
#[derive(Clone, Copy, Debug)]
pub struct ReadyRegistry<R>(pub R);

impl<R: GuardRegistry> GuardRegistryAsync for ReadyRegistry<R> {
    fn revision_async(&self) -> Reading<'_, Revision> {
        Box::pin(std::future::ready(self.0.revision()))
    }

    fn bound_count_async(&self, rev: Revision) -> Reading<'_, u64> {
        Box::pin(std::future::ready(self.0.bound_count(rev)))
    }

    fn digest_async(&self, rev: Revision) -> Reading<'_, Digest> {
        Box::pin(std::future::ready(self.0.digest(rev)))
    }

    fn guards_async<'a>(&'a self, rev: Revision, target: &'a Target) -> Reading<'a, Vec<GuardRef>> {
        Box::pin(std::future::ready(self.0.guards(rev, target)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_are_evaluated_in_the_order_of_their_declaration() {
        assert!(GuardFamily::Actors < GuardFamily::Formats);
        assert!(GuardFamily::Formats < GuardFamily::Kernel);
        assert!(BindingLevel::Capability < BindingLevel::Object);
    }
}
