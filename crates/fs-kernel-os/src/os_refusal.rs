//! The no of an OS part, typed.
//!
//! Pattern: Result Object - built by a constructor, never filled field by field. The OS crate is a leaf and does not know
//! `module::OsRefusal` (the edge form of the interfaces crate); the module edge maps [`OsRefusalKind`] to the interfaces kind
//! (`Forbidden` to `form-source-forbidden` 403), so what the OS says cannot be pulled apart on its way out.

use std::fmt;

/// Why an OS part said no. Closed on purpose: a new reason is a new variant and a new row at the module edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OsRefusalKind {
    /// The system or the person said no (a rule, a dialog, a policy): nothing was changed.
    Forbidden,
}

/// Pattern: Result Object - the refusal of an OS part with its kind and a short text for people.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OsRefusal {
    kind: OsRefusalKind,
    detail: String,
}

impl OsRefusal {
    /// The system or the person said no, with `detail`.
    #[must_use]
    pub fn forbidden(detail: &str) -> Self {
        Self {
            kind: OsRefusalKind::Forbidden,
            detail: detail.to_owned(),
        }
    }

    /// The kind.
    #[must_use]
    pub fn kind(&self) -> OsRefusalKind {
        self.kind
    }

    /// The text for people.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl fmt::Display for OsRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            OsRefusalKind::Forbidden => write!(f, "forbidden: {}", self.detail),
        }
    }
}

impl std::error::Error for OsRefusal {}
