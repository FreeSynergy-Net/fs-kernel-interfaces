//! The name of a request header.
//!
//! Pattern: Value Object - a lower-case header name; the floor list of those that never go out is here, once.

use fs_kernel_types::TypeProblem;

/// The headers a source fetch never sends (M-e): a credential, a cookie, a referrer, a proxy credential. A floor in code.
const NEVER: &[&str] = &[
    "authorization",
    "proxy-authorization",
    "cookie",
    "referer",
    "x-api-key",
];

/// Pattern: Value Object - the name of a header of an outgoing request, lower case, letters, digits and `-`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HeaderName(String);

impl HeaderName {
    /// The header named `name`.
    ///
    /// # Errors
    /// [`TypeProblem`]: empty, or a character a header name does not hold.
    pub fn parse(name: &str) -> Result<Self, TypeProblem> {
        if name.is_empty() {
            return Err(TypeProblem::Empty);
        }
        if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err(TypeProblem::Character);
        }
        Ok(Self(name.to_ascii_lowercase()))
    }

    /// The name, lower case.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether this header may never go out with a source fetch.
    #[must_use]
    pub fn is_forbidden(&self) -> bool {
        NEVER.contains(&self.0.as_str())
    }
}
