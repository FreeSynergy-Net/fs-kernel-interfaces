//! The rows that must end in one named refusal: K2 to K8, K12 and K13.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`, made by one macro (the rows differ in
//! the entry and the word only).

use async_trait::async_trait;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::support::{ask, refused_any, refused_with, t0};
use super::{Fixture, KitCode};
use crate::{FetchRefusal, LimiterHint, SourceParams};

/// K2: a redirect off the entry's allow-list is refused.
pub const REDIRECT_OFF_LIST: RuleId = RuleId::new("connection-fetch.redirect-off-list");
/// K3: a redirect to `http` is refused.
pub const REDIRECT_HTTP: RuleId = RuleId::new("connection-fetch.redirect-http");
/// K4: a name that resolves to a private address is refused.
pub const PRIVATE_ADDRESS: RuleId = RuleId::new("connection-fetch.private-address");
/// K5: a name with several addresses, one of them loopback, is refused.
pub const ANY_LOOPBACK: RuleId = RuleId::new("connection-fetch.any-address-loopback");
/// K6: a name with several addresses, one of them link-local, is refused.
pub const ANY_LINK_LOCAL: RuleId = RuleId::new("connection-fetch.any-address-link-local");
/// K7: an `http` endpoint is refused: https only.
pub const HTTPS_ONLY: RuleId = RuleId::new("connection-fetch.https-only");
/// K8: an answer bigger than the size cap is refused, so no byte reaches a parser.
pub const SIZE_CAP: RuleId = RuleId::new("connection-fetch.size-cap");
/// K9: an answer that takes longer than the time cap is refused.
pub const TIME_CAP: RuleId = RuleId::new("connection-fetch.time-cap");
/// K12: an entry with a credential is refused.
pub const CREDENTIAL_ENTRY: RuleId = RuleId::new("connection-fetch.credential-entry");
/// K13: a call the limiter did not admit is refused and goes nowhere.
pub const LIMITED: RuleId = RuleId::new("connection-fetch.limited");

/// K15: a backslash in the authority does not smuggle another host past the rule.
pub const BACKSLASH: RuleId = RuleId::new("connection-fetch.backslash-authority");
/// K16: a percent-encoded host or dot is read as the host the client would connect to, and is refused when off the list.
pub const PERCENT_HOST: RuleId = RuleId::new("connection-fetch.percent-encoded-host");
/// K17: a non-ASCII (IDNA) host is refused.
pub const IDNA_HOST: RuleId = RuleId::new("connection-fetch.idna-host");
/// K18: a host with a trailing dot is refused.
pub const TRAILING_DOT: RuleId = RuleId::new("connection-fetch.trailing-dot");
/// K19: a host that resolved to no address is refused: nothing is fetched without a checked address.
pub const UNRESOLVED: RuleId = RuleId::new("connection-fetch.unresolved");

/// K25: a name with several addresses, one in `64:ff9b:1::/48` (local-use NAT64), is refused as private.
pub const LOCAL_NAT64: RuleId = RuleId::new("connection-fetch.any-address-local-nat64");
/// K26: a name with several addresses, one in 192.88.99.0/24 (6to4 relay anycast), is refused as private.
pub const RELAY_ANYCAST: RuleId = RuleId::new("connection-fetch.any-address-relay-anycast");

macro_rules! any_refusal_row {
    ($row:ident, $id:ident, $entry:ident) => {
        pub(super) struct $row;

        #[async_trait(?Send)]
        impl<F: Fixture> Rule<F> for $row {
            fn id(&self) -> RuleId {
                $id
            }

            async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
                let entry = fixture.scenarios().$entry.clone();
                refused_any(&ask(fixture, &entry, t0()).await)
            }
        }
    };
}

any_refusal_row!(Backslash, BACKSLASH, backslash);
any_refusal_row!(PercentHost, PERCENT_HOST, percent_host);
any_refusal_row!(IdnaHost, IDNA_HOST, idna_host);
any_refusal_row!(TrailingDot, TRAILING_DOT, trailing_dot);

macro_rules! refusal_row {
    ($row:ident, $id:ident, $entry:ident, $word:expr) => {
        pub(super) struct $row;

        #[async_trait(?Send)]
        impl<F: Fixture> Rule<F> for $row {
            fn id(&self) -> RuleId {
                $id
            }

            async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
                let entry = fixture.scenarios().$entry.clone();
                refused_with(&ask(fixture, &entry, t0()).await, $word)
            }
        }
    };
}

refusal_row!(
    RedirectOffList,
    REDIRECT_OFF_LIST,
    redirect_off_list,
    FetchRefusal::OffList
);
refusal_row!(
    RedirectHttp,
    REDIRECT_HTTP,
    redirect_http,
    FetchRefusal::NotHttps
);
refusal_row!(
    PrivateAddress,
    PRIVATE_ADDRESS,
    private,
    FetchRefusal::Private
);
refusal_row!(AnyLoopback, ANY_LOOPBACK, mixed, FetchRefusal::Private);
refusal_row!(
    AnyLinkLocal,
    ANY_LINK_LOCAL,
    link_local,
    FetchRefusal::Private
);
refusal_row!(HttpsOnly, HTTPS_ONLY, http_endpoint, FetchRefusal::NotHttps);
refusal_row!(SizeCap, SIZE_CAP, oversize, FetchRefusal::TooBig);
refusal_row!(TimeCap, TIME_CAP, slow, FetchRefusal::TooSlow);
refusal_row!(
    CredentialEntry,
    CREDENTIAL_ENTRY,
    credentialed,
    FetchRefusal::NoCredentialAllowed
);

/// K13 is a refusal row with a limiter that says `NotYet`, and it must not touch the network.
pub(super) struct Limited;

#[async_trait(?Send)]
impl<F: Fixture> Rule<F> for Limited {
    fn id(&self) -> RuleId {
        LIMITED
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let entry = fixture.scenarios().ok.clone();
        let before = fixture.network_calls();
        let ctl = fixture.ctl(t0()).limited_by(LimiterHint::NotYet {
            until: super::support::later(t0(), std::time::Duration::from_secs(30)),
        });
        let answer = fixture
            .fetcher()
            .fetch(&entry, &SourceParams::none(), &ctl)
            .await;
        if fixture.network_calls() != before {
            return super::support::fail(KitCode::Delivered);
        }
        refused_with(&answer, FetchRefusal::Limited)
    }
}

refusal_row!(Unresolved, UNRESOLVED, unresolved, FetchRefusal::Unresolved);

refusal_row!(LocalNat64, LOCAL_NAT64, local_nat64, FetchRefusal::Private);
refusal_row!(
    RelayAnycast,
    RELAY_ANYCAST,
    relay_anycast,
    FetchRefusal::Private
);
