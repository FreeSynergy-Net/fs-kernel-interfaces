//! The AI actor of an ask: who the model speaks as.
//!
//! Pattern: Value Object (a narrow wrapper). Deviation: fs-kernel-types has no reference to an AI actor (`PersonRef` names a
//! human: "a person is always a reference to the person"), so this wraps the object reference the run mark itself uses
//! (`ObjectRef`, kind + id of the `core.ai` instance). Replaced by the real actor reference when the actor standard has one.

use fs_kernel_interfaces::object::ObjectRef;

/// Pattern: Value Object - the AI instance (`core.ai`) an ask and every event of its answer belong to. The rights are its
/// own within the run, never the person's.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AiActor(ObjectRef);

impl AiActor {
    /// The AI actor that is the object `instance`. The door or the session attested it; it is never read from model output.
    #[must_use]
    pub fn new(instance: ObjectRef) -> Self {
        Self(instance)
    }

    /// The instance object.
    #[must_use]
    pub fn instance(&self) -> &ObjectRef {
        &self.0
    }
}
