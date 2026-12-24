//! Which operator a refusal comes from.
//!
//! Pattern: Value Object - a kind and an instance, both checked.

use fs_kernel_decision::OperatorKind;
use fs_kernel_types::CheckedName;

use super::InstanceName;

/// Pattern: Value Object - one operator as the door names it: its kind (code) and its instance (the object made from it).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperatorRef {
    kind: OperatorKind,
    instance: InstanceName,
}

impl OperatorRef {
    /// The operator `instance` of `kind`.
    #[must_use]
    pub fn new(kind: OperatorKind, instance: InstanceName) -> Self {
        Self { kind, instance }
    }

    /// The door itself: the operator of a refusal that comes from the step, not from one guard.
    ///
    /// # Panics
    /// Never: both words are valid names.
    #[must_use]
    pub fn door() -> Self {
        Self::new(
            OperatorKind::fixed("guard.door"),
            InstanceName::parse("step").expect("a valid instance name"),
        )
    }

    /// The kind.
    #[must_use]
    pub fn kind(&self) -> &OperatorKind {
        &self.kind
    }

    /// The instance.
    #[must_use]
    pub fn instance(&self) -> &InstanceName {
        &self.instance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_door_is_an_operator_too() {
        let door = OperatorRef::door();
        assert_eq!(door.kind().to_string(), "guard.door");
        assert_eq!(door.instance().to_string(), "step");
    }
}
