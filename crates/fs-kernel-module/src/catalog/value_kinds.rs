//! The install check of the `of` key of a field: what the catalog needs from the value kind graph, and the refusal reason for a missing checker.
//!
//! Pattern: Dependency Inversion (the catalog asks a small trait; the host and its registry answer it) + Specification (one check, fail closed).
//! The kernel never links a format crate: the graph is data registered at install, the checker code is the host's business.

use super::{CatalogKind, CatalogProblem, ModuleCatalog};
use fs_kernel_interfaces::object::KindName;
use fs_kernel_types::BasicType;

/// What the install check asks of the kind graph: the basic type a value kind stores its values as.
///
/// `None` = the graph does not know the kind. The host implements it over its registry; [`FakeValueKindGraph`](crate::FakeValueKindGraph)
/// (feature `conformance`) knows the eleven standard names.
pub trait ValueKindGraph {
    /// The basic type of the values of the kind `kind`, `None` when the graph holds no such kind.
    fn basic_of(&self, kind: &KindName) -> Option<BasicType>;
}

/// The named refusal reason for a field whose `of` kind has no checker at run time: WRITES of that field refuse, READS of stored values keep working.
///
/// The catalog side only names it; the host registry decides when it applies. "No checker" is never read as "accepted" (fail closed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckerMissing;

impl CheckerMissing {
    /// The fixed code of the reason.
    pub const CODE: &'static str = "of-checker-missing";

    /// The fixed code of the reason (`of-checker-missing`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        Self::CODE
    }
}

impl std::fmt::Display for CheckerMissing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            "no checker for the value kind of this field: writes refuse, reads keep working",
        )
    }
}

impl std::error::Error for CheckerMissing {}

impl ModuleCatalog {
    /// The install check of every `of` of the catalog (own and inherited fields of every kind) against the kind graph. It runs in addition to
    /// [`ModuleCatalog::parse`], which only reads the key.
    ///
    /// A catalog without any `of` is accepted whatever `graph` is. Fail closed otherwise.
    ///
    /// # Errors
    /// [`CatalogProblem`] with the path `kinds[i].fields[j].of`: `catalog-of-no-graph` (an `of` and no graph), `catalog-of-unknown-kind` (the graph
    /// does not know the kind) or `catalog-of-basic-mismatch` (the basic type of the field is not the one of the kind; `of` only narrows).
    pub fn check_value_kinds(
        &self,
        graph: Option<&dyn ValueKindGraph>,
    ) -> Result<(), CatalogProblem> {
        for (i, kind) in self.kinds.iter().enumerate() {
            check_kind(i, kind, graph)?;
        }
        Ok(())
    }
}

fn check_kind(
    index: usize,
    kind: &CatalogKind,
    graph: Option<&dyn ValueKindGraph>,
) -> Result<(), CatalogProblem> {
    for (j, field) in kind.fields.iter().enumerate() {
        let Some(of) = field.of() else { continue };
        let path = format!("kinds[{index}].fields[{j}].of");
        let Some(graph) = graph else {
            return Err(CatalogProblem::new("catalog-of-no-graph", path));
        };
        match graph.basic_of(of) {
            None => return Err(CatalogProblem::new("catalog-of-unknown-kind", path)),
            Some(basic) if basic != field.basic => {
                return Err(CatalogProblem::new("catalog-of-basic-mismatch", path));
            }
            Some(_) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::CheckerMissing;

    #[test]
    fn the_missing_checker_has_a_fixed_code_and_text() {
        // kills: a changed code (the host matches it) or a text that says "accepted"
        assert_eq!(CheckerMissing.code(), "of-checker-missing");
        assert_eq!(CheckerMissing::CODE, "of-checker-missing");
        let text = CheckerMissing.to_string();
        assert!(text.contains("writes refuse") && text.contains("reads keep working"));
    }
}
