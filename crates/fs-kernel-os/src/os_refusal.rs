//! The no of an OS part, typed: ONE refusal type for the whole object.
//!
//! Pattern: Result Object - built by a constructor, never filled field by field. The OS crate is a leaf and does not know
//! `module::Refusal` (the edge form of the interfaces crate); the module edge maps the kind by its CODE ([`OsRefusalKind::code`]),
//! so no free text decides anything on the way out: the detail is for people only. "Not possible here" (the former
//! `Unsupported`, ADR 0045) is the kind [`OsRefusalKind::Unsupported`], not a second type.

use std::fmt;

/// Why an OS part said no. Closed on purpose: a new reason is a new variant, a new code and a new row at the module edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OsRefusalKind {
    /// The system or the person said no (a rule, a dialog, a policy): nothing was changed.
    Forbidden,
    /// Not possible on this family: the part is declared away or the system has no way (fail closed).
    Unsupported,
    /// The system could not be asked or its answer cannot be trusted: "unknown", never a guess.
    CannotProve,
}

impl OsRefusalKind {
    /// The stable code the module edge maps (never free text).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Forbidden => "forbidden",
            Self::Unsupported => "unsupported",
            Self::CannotProve => "cannot-prove",
        }
    }
}

/// Pattern: Result Object - the refusal of an OS part with its kind, the capability it is about (if any) and a short text for people.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OsRefusal {
    kind: OsRefusalKind,
    capability: Option<String>,
    detail: String,
}

impl OsRefusal {
    /// The system or the person said no, with `detail`.
    #[must_use]
    pub fn forbidden(detail: &str) -> Self {
        Self::of(OsRefusalKind::Forbidden, None, detail)
    }

    /// Not possible: `capability` (an id like `package.update`) has no way here, with the reason.
    #[must_use]
    pub fn unsupported(capability: impl Into<String>, reason: impl Into<String>) -> Self {
        Self::of(
            OsRefusalKind::Unsupported,
            Some(capability.into()),
            &reason.into(),
        )
    }

    /// The system could not be asked or could not be proven, with `detail`.
    #[must_use]
    pub fn cannot_prove(detail: &str) -> Self {
        Self::of(OsRefusalKind::CannotProve, None, detail)
    }

    fn of(kind: OsRefusalKind, capability: Option<String>, detail: &str) -> Self {
        Self {
            kind,
            capability,
            detail: detail.to_owned(),
        }
    }

    /// The kind.
    #[must_use]
    pub fn kind(&self) -> OsRefusalKind {
        self.kind
    }

    /// The stable code of the kind.
    #[must_use]
    pub fn code(&self) -> &'static str {
        self.kind.code()
    }

    /// The capability it is about (`Unsupported`), when there is one.
    #[must_use]
    pub fn capability(&self) -> Option<&str> {
        self.capability.as_deref()
    }

    /// The text for people (never read by a machine).
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl fmt::Display for OsRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.capability {
            Some(capability) => write!(f, "{}: {capability} ({})", self.code(), self.detail),
            None => write!(f, "{}: {}", self.code(), self.detail),
        }
    }
}

impl std::error::Error for OsRefusal {}
