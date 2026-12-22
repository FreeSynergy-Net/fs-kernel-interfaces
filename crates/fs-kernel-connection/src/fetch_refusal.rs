//! Why a fetch said no.
//!
//! Pattern: none, a catalog of stable codes as an enum with total `match`es (as `fs_kernel_types_conformance::ConformanceCode`).

use fs_kernel_types::coded::ErrorCode;

use crate::AddressRefusal;

/// A refusal of a fetch: a word, never an address or a byte of the answer. Message key: `connection-fetch-refusal-` and the name.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FetchRefusal {
    /// The address (also after a redirect) is not on the entry's allow-list.
    OffList,
    /// Too many redirects, or a redirect without a target.
    Redirect,
    /// The host, or one of the addresses it resolved to, is private, loopback or link-local.
    Private,
    /// The endpoint or a redirect is not https.
    NotHttps,
    /// The answer is bigger than the size cap.
    TooBig,
    /// The answer took longer than the time cap.
    TooSlow,
    /// The entry's `Expires` has not passed and nothing may be fetched yet.
    NotYetExpired,
    /// The source cannot be reached and there is no cached answer.
    Offline,
    /// The limiter did not admit the call.
    Limited,
    /// The entry holds a credential, or the address carries one: a source fetch has none.
    NoCredentialAllowed,
    /// The host resolved to no address: nothing is checked, so nothing is fetched.
    Unresolved,
    /// The range asked lies outside the answer.
    RangeNotSatisfiable,
    /// The answer to a range is not the range asked: the whole body, a wrong length, or a `Content-Range` that does not match.
    BadRange,
    /// The entry is not known, or its address is unusable.
    Unknown,
}

impl ErrorCode for FetchRefusal {
    const PREFIX: &'static str = "connection-fetch-refusal-";
    const ALL: &'static [Self] = &[
        Self::OffList,
        Self::Redirect,
        Self::Private,
        Self::NotHttps,
        Self::TooBig,
        Self::TooSlow,
        Self::NotYetExpired,
        Self::Offline,
        Self::Limited,
        Self::NoCredentialAllowed,
        Self::Unresolved,
        Self::RangeNotSatisfiable,
        Self::BadRange,
        Self::Unknown,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::OffList => "off-list",
            Self::Redirect => "redirect",
            Self::Private => "private",
            Self::NotHttps => "not-https",
            Self::TooBig => "too-big",
            Self::TooSlow => "too-slow",
            Self::NotYetExpired => "not-yet-expired",
            Self::Offline => "offline",
            Self::Limited => "limited",
            Self::NoCredentialAllowed => "no-credential-allowed",
            Self::Unresolved => "unresolved",
            Self::RangeNotSatisfiable => "range-not-satisfiable",
            Self::BadRange => "bad-range",
            Self::Unknown => "unknown",
        }
    }
}

impl FetchRefusal {
    /// The stable code, such as `not-https`.
    #[must_use]
    pub fn code(self) -> &'static str {
        self.as_str()
    }
}

impl From<AddressRefusal> for FetchRefusal {
    fn from(refusal: AddressRefusal) -> Self {
        match refusal {
            AddressRefusal::Scheme => Self::NotHttps,
            AddressRefusal::Credentials => Self::NoCredentialAllowed,
            AddressRefusal::Private => Self::Private,
            AddressRefusal::OffList | AddressRefusal::Port => Self::OffList,
            AddressRefusal::Unresolved => Self::Unresolved,
            AddressRefusal::Host => Self::Unknown,
        }
    }
}
