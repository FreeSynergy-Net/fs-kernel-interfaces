//! What a guard is bound to.
//!
//! Pattern: Value Object - private fields, built only from already-checked parts.

use fs_kernel_types::contract_name::{CommandKey, KindName, MarkName};

/// Pattern: Value Object - the target of a binding and of a pass: a capability on a kind (`Capability`), or on one object of
/// that kind described by its marks (`Object`). There is no public struct literal; the two constructors take parts that were
/// checked already, so a target never holds a bare string.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    capability: CommandKey,
    kind: KindName,
    marks: Option<Vec<MarkName>>,
}

impl Target {
    /// The capability `capability` on the kind `kind`.
    #[must_use]
    pub fn capability(capability: CommandKey, kind: KindName) -> Self {
        Self {
            capability,
            kind,
            marks: None,
        }
    }

    /// The capability on one object of `kind` carrying `marks` (sorted, each once: two spellings of one set are equal).
    #[must_use]
    pub fn object(capability: CommandKey, kind: KindName, mut marks: Vec<MarkName>) -> Self {
        marks.sort();
        marks.dedup();
        Self {
            capability,
            kind,
            marks: Some(marks),
        }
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
        self.marks.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use fs_kernel_types::CheckedName;

    use super::*;

    fn target(marks: &[&str]) -> Target {
        let marks = marks
            .iter()
            .map(|m| MarkName::parse(m).expect("a mark"))
            .collect();
        Target::object(
            CommandKey::parse("note.update").expect("a key"),
            KindName::parse("Note").expect("a kind"),
            marks,
        )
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
