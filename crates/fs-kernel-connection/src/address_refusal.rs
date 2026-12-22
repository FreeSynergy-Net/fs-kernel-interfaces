//! Why an address was refused.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

/// A refusal of the [`crate::AddressRule`]: a word, never the address. Message key: `url.` and the name (the codes `url.scheme`,
/// `url.host`, `url.credentials` and `url.private` are the ones `fs-events` always answered).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AddressRefusal {
    /// Not an address of an allowed scheme (a source: https only).
    Scheme,
    /// No host, or not a readable address.
    Host,
    /// The address carries a user name or password.
    Credentials,
    /// The host, or an address it resolves to, is private, loopback, link-local or otherwise not public.
    Private,
    /// The host is not in the allow-list of the entry.
    OffList,
    /// The address names a port (a source goes to the default port only).
    Port,
    /// A source host that was not resolved: nothing was checked, so nothing may be fetched.
    Unresolved,
}

impl ErrorCode for AddressRefusal {
    const PREFIX: &'static str = "url.";
    const ALL: &'static [Self] = &[
        Self::Scheme,
        Self::Host,
        Self::Credentials,
        Self::Private,
        Self::OffList,
        Self::Port,
        Self::Unresolved,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Scheme => "scheme",
            Self::Host => "host",
            Self::Credentials => "credentials",
            Self::Private => "private",
            Self::OffList => "off-list",
            Self::Port => "port",
            Self::Unresolved => "unresolved",
        }
    }
}

impl AddressRefusal {
    /// The stable code as text, such as `url.private`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Scheme => "url.scheme",
            Self::Host => "url.host",
            Self::Credentials => "url.credentials",
            Self::Private => "url.private",
            Self::OffList => "url.off-list",
            Self::Port => "url.port",
            Self::Unresolved => "url.unresolved",
        }
    }
}
