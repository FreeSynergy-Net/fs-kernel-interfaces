//! The parameters of a fetch.
//!
//! Pattern: Value Object - typed members only.

use fs_kernel_types::TypeProblem;

use crate::ParamMember;

/// Pattern: Value Object - the parameters of one fetch: at most one member of each kind (a cell, a tile, a date window), all typed
/// and coarsened. The only things that leave the machine besides the entry's own address.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SourceParams(Vec<ParamMember>);

impl SourceParams {
    /// No parameters.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// These parameters and one more member.
    ///
    /// # Errors
    /// [`TypeProblem::Character`] when a member of that kind is already there.
    pub fn with(mut self, member: ParamMember) -> Result<Self, TypeProblem> {
        if self.0.iter().any(|m| m.kind() == member.kind()) {
            return Err(TypeProblem::Character);
        }
        self.0.push(member);
        Ok(self)
    }

    /// The members.
    #[must_use]
    pub fn members(&self) -> &[ParamMember] {
        &self.0
    }

    /// The byte range, if there is one.
    #[must_use]
    pub fn byte_range(&self) -> Option<crate::ByteRange> {
        self.0.iter().find_map(|m| match m {
            ParamMember::Range(r) => Some(*r),
            _ => None,
        })
    }

    /// The text that names these parameters in a cache key: sorted, so the order of `with` calls does not matter.
    #[must_use]
    pub fn cache_key(&self) -> String {
        let mut parts: Vec<String> = self.0.iter().map(|m| m.key()).collect();
        parts.sort();
        parts.join(";")
    }
}
