//! What a guard is bound to.
//!
//! Pattern: Value Object - private fields, built only from already-checked parts.

use fs_kernel_types::ObjectId;
use fs_kernel_types::contract_name::{CommandKey, KindName, MarkName};

/// Pattern: Value Object - the target of a binding and of a pass: a capability on a kind (`Capability`), or on one object of
/// that kind (`Object`: its id and its marks). There is no public struct literal; the two constructors take parts that were
/// checked already, so a target never holds a bare string.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    capability: CommandKey,
    kind: KindName,
    object: Option<ObjectTarget>,
}

/// The object part of an object target.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ObjectTarget {
    id: ObjectId,
    marks: Vec<MarkName>,
}

impl Target {
    /// The capability `capability` on the kind `kind`.
    #[must_use]
    pub fn capability(capability: CommandKey, kind: KindName) -> Self {
        Self {
            capability,
            kind,
            object: None,
        }
    }

    /// The capability on the object `id` of `kind` carrying `marks` (sorted, each once: two spellings of one set are equal). Two
    /// objects with the same marks are two targets, so a pass for one never opens the other.
    #[must_use]
    pub fn object(
        capability: CommandKey,
        kind: KindName,
        id: ObjectId,
        mut marks: Vec<MarkName>,
    ) -> Self {
        marks.sort();
        marks.dedup();
        Self {
            capability,
            kind,
            object: Some(ObjectTarget { id, marks }),
        }
    }

    /// The id of the object of an object target; `None` for a capability target.
    #[must_use]
    pub fn object_id(&self) -> Option<&ObjectId> {
        self.object.as_ref().map(|o| &o.id)
    }

    /// The capability.
    #[must_use]
    pub fn capability_key(&self) -> &CommandKey {
        &self.capability
    }

    /// The kind.
    #[must_use]
    pub fn kind(&self) -> &KindName {
        &self.kind
    }

    /// The marks of an object target; `None` for a capability target.
    #[must_use]
    pub fn marks(&self) -> Option<&[MarkName]> {
        self.object.as_ref().map(|o| o.marks.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use fs_kernel_types::CheckedName;

    use super::*;

    fn id(last: u8) -> ObjectId {
        let mut bytes = [0_u8; 16];
        bytes[6] = 0x70;
        bytes[8] = 0x80;
        bytes[15] = last;
        ObjectId(bytes)
    }

    fn target(marks: &[&str]) -> Target {
        target_of(1, marks)
    }

    fn target_of(object: u8, marks: &[&str]) -> Target {
        let marks = marks
            .iter()
            .map(|m| MarkName::parse(m).expect("a mark"))
            .collect();
        Target::object(
            CommandKey::parse("note.update").expect("a key"),
            KindName::parse("Note").expect("a kind"),
            id(object),
            marks,
        )
    }

    #[test]
    fn two_objects_with_the_same_marks_are_two_targets() {
        assert_ne!(target_of(1, &["a"]), target_of(2, &["a"]));
        assert_eq!(target_of(1, &["a"]).object_id(), Some(&id(1)));
    }

    #[test]
    fn two_spellings_of_one_set_of_marks_are_one_target() {
        assert_eq!(target(&["b", "a", "a"]), target(&["a", "b"]));
        assert_ne!(target(&["a"]), target(&["b"]));
    }

    #[test]
    fn a_capability_target_has_no_marks() {
        let t = Target::capability(
            CommandKey::parse("note.update").expect("a key"),
            KindName::parse("Note").expect("a kind"),
        );
        assert!(t.marks().is_none());
        assert_ne!(t, target(&[]));
    }
}
