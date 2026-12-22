//! The entries the rows ask.
//!
//! Pattern: Value Object - names of entries of the implementor's own catalog, one per situation.

use crate::SourceRef;

/// Pattern: Value Object - for each situation a row needs, the name of an entry the implementor made for it (the fake: the
/// `sample.*` entries; a real implementation: entries of a local test server with recorded answers).
#[derive(Clone, Debug)]
pub struct Scenarios {
    /// A good entry: answers a small body, https, on its list.
    pub ok: SourceRef,
    /// An entry whose answer redirects to a host that is not on its list.
    pub redirect_off_list: SourceRef,
    /// An entry whose answer redirects to an `http` address.
    pub redirect_http: SourceRef,
    /// An entry whose host resolves to a private address.
    pub private: SourceRef,
    /// An entry whose host resolves to several addresses, one of them loopback.
    pub mixed: SourceRef,
    /// An entry whose host resolves to several addresses, one of them link-local.
    pub link_local: SourceRef,
    /// An entry whose endpoint is `http`.
    pub http_endpoint: SourceRef,
    /// An entry whose answer is bigger than the size cap of [`super::Fixture::ctl`].
    pub oversize: SourceRef,
    /// An entry whose answer takes longer than the time cap of [`super::Fixture::ctl`].
    pub slow: SourceRef,
    /// An entry whose answer holds for some minutes (`Expires` in the future of the call).
    pub expiring: SourceRef,
    /// An entry whose sheet names a credential.
    pub credentialed: SourceRef,
    /// An entry whose address hides another host behind a backslash in the authority.
    pub backslash: SourceRef,
    /// An entry whose host is written with a percent-encoded dot.
    pub percent_host: SourceRef,
    /// An entry whose host is non-ASCII (IDNA).
    pub idna_host: SourceRef,
    /// An entry whose host ends in a dot.
    pub trailing_dot: SourceRef,
    /// An entry whose host resolves to several addresses, one in `64:ff9b:1::/48` (local-use NAT64).
    pub local_nat64: SourceRef,
    /// An entry whose host resolves to several addresses, one in 192.88.99.0/24 (6to4 relay anycast).
    pub relay_anycast: SourceRef,
    /// An entry whose host resolves to no address at all.
    pub unresolved: SourceRef,
    /// An entry that serves a file of at least 100 bytes and honours `Range`.
    pub ranged: SourceRef,
    /// The whole file of `ranged`, to compare ranges with.
    pub ranged_content: Vec<u8>,
    /// An entry like `ranged` whose server ignores `Range` and answers the whole body.
    pub range_ignored: SourceRef,
    /// An entry like `ranged` whose server answers a range one byte short.
    pub range_short: SourceRef,
    /// An entry like `ranged` whose server answers a `Content-Range` that does not match the request.
    pub range_mismatch: SourceRef,
}
