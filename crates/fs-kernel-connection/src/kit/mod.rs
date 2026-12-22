//! The conformance kit of the fetch standard: ONE suite, run over every implementation (feature `kit`).
//!
//! An implementor writes a [`Fixture`] (its fetcher, the entries of [`Scenarios`] and the doors into it) and runs [`FetchSuite`]
//! with [`run`]. The rows:
//!
//! | row | id | holds when |
//! |---|---|---|
//! | K1 | [`ANSWER`] | a good entry is answered, bytes inside the cap |
//! | K2 | [`REDIRECT_OFF_LIST`] | a redirect off the allow-list is refused as off-list |
//! | K3 | [`REDIRECT_HTTP`] | a redirect to `http` is refused as not-https |
//! | K4 | [`PRIVATE_ADDRESS`] | a name resolving to a private address is refused as private |
//! | K5 | [`ANY_LOOPBACK`] | a name with several addresses, one loopback, is refused as private |
//! | K6 | [`ANY_LINK_LOCAL`] | a name with several addresses, one link-local, is refused as private |
//! | K7 | [`HTTPS_ONLY`] | an `http` endpoint is refused as not-https |
//! | K8 | [`SIZE_CAP`] | an answer over the size cap is refused as too-big: no byte reaches a parser |
//! | K9 | [`TIME_CAP`] | an answer over the time cap is refused as too-slow |
//! | K10 | [`EXPIRES`] | a second call before `Expires` is served from the cache or refused, the source is not asked |
//! | K11 | [`NO_CREDENTIAL_SENT`] | no credential, cookie, `Authorization`, `Referer` or proxy credential goes out |
//! | K12 | [`CREDENTIAL_ENTRY`] | an entry with a credential is refused |
//! | K13 | [`LIMITED`] | a call the limiter did not admit is refused as limited and sends nothing |
//! | K14 | [`OFFLINE_AGED`] | offline, the last cached answer comes with its age, marked offline |
//! | K15 | [`BACKSLASH`] | a backslash in the authority smuggles no other host past the rule |
//! | K16 | [`PERCENT_HOST`] | a percent-encoded host or dot is read as the host a client connects to; off the list it is refused |
//! | K17 | [`IDNA_HOST`] | a non-ASCII (IDNA) host is refused |
//! | K18 | [`TRAILING_DOT`] | a host with a trailing dot is refused |
//! | K19 | [`UNRESOLVED`] | a host that resolved to no address is refused as unresolved |
//!
//! | K20 | [`RANGE_HONOURED`] | a byte range gives exactly the bytes asked |
//! | K21 | [`RANGE_CAP`] | a range longer than the size cap is refused as too-big and nothing goes out |
//! | K22 | [`RANGE_WHOLE_BODY`] | a server that ignores `Range` and sends the whole body is refused as bad-range |
//! | K23 | [`RANGE_OUTSIDE`] | a range outside the file is refused as range-not-satisfiable |
//! | K24 | [`RANGE_WRONG_LENGTH`] | a wrong length or a `Content-Range` that does not match is refused as bad-range |
//!
//! | K25 | [`LOCAL_NAT64`] | a name with several addresses, one in `64:ff9b:1::/48`, is refused as private |
//! | K26 | [`RELAY_ANYCAST`] | a name with several addresses, one in 192.88.99.0/24, is refused as private |
//!
//! The rows run in this order on one fixture; the offline row is last and restores the network.
//!
//! Pattern: Template Method (the frame of `fs-kernel-types-conformance` runs a fixed list) with one Strategy object per row. It follows the
//! ROWS, not semver: a new row is meant to break every fixture. Test equipment: feature `kit`.

mod answer_rows;
mod cache_rows;
mod code;
mod fixture;
mod range_rows;
mod refusal_rows;
mod scenarios;
mod suite;
mod support;

pub use answer_rows::{ANSWER, NO_CREDENTIAL_SENT};
pub use cache_rows::{EXPIRES, OFFLINE_AGED};
pub use code::KitCode;
pub use fixture::Fixture;
pub use fs_kernel_types_conformance::{Need, Options, Report, RuleId, run};
pub use range_rows::{
    RANGE_CAP, RANGE_HONOURED, RANGE_OUTSIDE, RANGE_WHOLE_BODY, RANGE_WRONG_LENGTH,
};
pub use refusal_rows::{
    ANY_LINK_LOCAL, ANY_LOOPBACK, BACKSLASH, CREDENTIAL_ENTRY, HTTPS_ONLY, IDNA_HOST, LIMITED,
    LOCAL_NAT64, PERCENT_HOST, PRIVATE_ADDRESS, REDIRECT_HTTP, REDIRECT_OFF_LIST, RELAY_ANYCAST,
    SIZE_CAP, TIME_CAP, TRAILING_DOT, UNRESOLVED,
};
pub use scenarios::Scenarios;
pub use suite::FetchSuite;
