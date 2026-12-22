//! Why a host list was refused.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A host allow-list that is not made of plain host names. Message key: `connection-host-list-` and the name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HostListProblem {
    /// The list is empty: a source with no host may go nowhere.
    Empty,
    /// A name holds a wildcard.
    Wildcard,
    /// A name is an IP address.
    IpLiteral,
    /// A name holds a port, a user, a path or a scheme.
    NotAPlainName,
    /// A name is not a valid host name (characters, labels, length), or has no dot.
    BadName,
}

impl ErrorCode for HostListProblem {
    const PREFIX: &'static str = "connection-host-list-";
    const ALL: &'static [Self] = &[
        Self::Empty,
        Self::Wildcard,
        Self::IpLiteral,
        Self::NotAPlainName,
        Self::BadName,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Wildcard => "wildcard",
            Self::IpLiteral => "ip-literal",
            Self::NotAPlainName => "not-a-plain-name",
            Self::BadName => "bad-name",
        }
    }
}
