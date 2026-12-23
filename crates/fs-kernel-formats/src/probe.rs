//! Pattern: Chain of Responsibility (the links for an address) – each [`Probe`] knows ONE way to find out what an
//! address serves (its scheme, a `Content-Type`, a `Link` header, a `.well-known` document). Deviation: as for the
//! sniffers, the order is data and the caller decides where to stop (first hit).
//!
//! Security shape: a probe has no network of its own. It is handed ONE [`Fetcher`]; the bounds (size, time,
//! redirects), the guard against private addresses and the rule "only on the person's act" live in that one object
//! (built with the URL probes, reviewed as a security module), not in every probe. Offline the fetcher is simply not
//! handed in, and a probe that needs it says nothing.

use fs_kernel_registry::Keyed;
use fs_kernel_types::MediaType;

use crate::Candidate;

/// An address, already parsed by the caller with a real URL parser. This crate parses no addresses.
///
/// The parts cannot be changed after it is made and are read through accessors. They are still only what the caller
/// handed in: that [`Address::host`] really is the host of [`Address::whole`] is checked where the request is made
/// ([`Fetcher`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address {
    scheme: String,
    host: Option<String>,
    whole: String,
}

impl Address {
    /// An address from the parts a URL parser gave. `None` when the scheme is not a scheme (RFC 3986: a letter, then
    /// letters, digits, `+`, `-`, `.`).
    #[must_use]
    pub fn new(scheme: &str, host: Option<&str>, whole: &str) -> Option<Self> {
        let scheme = scheme.to_ascii_lowercase();
        let ok = scheme
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase())
            && scheme
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "+-.".contains(c));
        ok.then(|| Self {
            scheme,
            host: host.map(|h| h.trim_end_matches('.').to_ascii_lowercase()),
            whole: whole.to_owned(),
        })
    }

    /// The scheme, lower case, without the colon (`https`, `webcal`, `geo`).
    #[must_use]
    pub fn scheme(&self) -> &str {
        &self.scheme
    }

    /// The host, lower case, when the scheme has one. This is what declared host patterns are matched against.
    #[must_use]
    pub fn host(&self) -> Option<&str> {
        self.host.as_deref()
    }

    /// The whole address as the parser normalised it. This is what a fetcher requests.
    #[must_use]
    pub fn whole(&self) -> &str {
        &self.whole
    }
}

/// What one request gave: the head of the answer, never more.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Fetched {
    /// The `Content-Type` of the answer, when it had a readable one. A claim.
    pub content_type: Option<MediaType>,
    /// The targets of `Link` headers by relation (`alternate`, `service-desc`), as `(rel, type, address)`.
    pub links: Vec<(String, Option<MediaType>, String)>,
    /// The first bytes of the body, at most [`HEAD_LIMIT`](crate::HEAD_LIMIT).
    pub head: Vec<u8>,
}

/// Why a request was not made or gave nothing. Kept apart from "nobody can open this": a thing that could not be
/// asked is reported as not asked.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NotFetched {
    /// The fetcher's rules refuse the address (a private address, a scheme it does not speak, a bound).
    Refused(String),
    /// The address could not be reached.
    Unreachable(String),
}

/// Pattern: Port - The ONE door to the network for all probes. Its maker sets and enforces the bounds; a probe cannot widen them.
///
/// Rule for every fetcher (a conformance rule of the URL probes): it parses [`Address::whole`] itself, takes the host
/// from what it really requests, and refuses with [`NotFetched::Refused`] when that host is not [`Address::host`]. A
/// host pattern that matched one host must never lead to a request to another (confused deputy); the same holds for
/// every redirect it follows.
pub trait Fetcher {
    /// ONE request to `address`, asking for the media types in `accept` (in that order of preference).
    ///
    /// # Errors
    /// [`NotFetched`] when the request is refused by the fetcher's rules or the address is not reachable.
    fn get(&mut self, address: &Address, accept: &[MediaType]) -> Result<Fetched, NotFetched>;
}

/// Pattern: Chain of Responsibility - One way to find out what an address serves. A new discovery standard is a new object in the registry.
pub trait Probe: Keyed + Send + Sync {
    /// Whether this probe asks the network. One that does not (scheme, declared host patterns) also works offline and
    /// tells nobody that the person asked.
    fn needs_network(&self) -> bool;

    /// What the address may serve; empty when this probe cannot tell. `net` is `None` offline or when the person has
    /// not acted; a probe that needs the network then answers nothing and never finds another way out.
    fn probe(&self, address: &Address, net: Option<&mut dyn Fetcher>) -> Vec<Candidate>;
}
