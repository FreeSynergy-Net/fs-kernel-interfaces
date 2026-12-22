//! The address rule: which addresses a fetch may go to (moved from `fs-events/src/ssrf.rs`, R7/K4, extended by Rev 5 of the
//! connection contract).
//!
//! Pattern: Specification - one pure check (no sockets, no DNS inside: the answer of the resolver is passed in), so the crate
//! compiles for every platform. A real implementation resolves once, checks EVERY address, connects to exactly that checked
//! address and checks every redirect again.

use std::net::IpAddr;

use crate::global_address::is_global;
use crate::{AddressRefusal, HostList};

/// The schemes of a feed address (`webcal` is https).
const FEED_SCHEMES: &[&str] = &["https", "webcal"];
/// The one scheme of a public source: https only, a floor no data lifts (M-d).
const SOURCE_SCHEMES: &[&str] = &["https"];

/// Pattern: Specification - the rule every outside address passes. Two shapes, both made here: [`AddressRule::feed`] (a feed a
/// person subscribed to: https or webcal, any public host) and [`AddressRule::source`] (a public source entry: https only, the
/// default port, only the hosts of the entry's allow-list, and a host that was not resolved is refused).
#[derive(Clone, Debug)]
pub struct AddressRule {
    schemes: &'static [&'static str],
    hosts: Option<HostList>,
    any_port: bool,
}

/// An address whose text passed the rule; the host still has to be resolved and its addresses checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedUrl {
    host: String,
}

impl CheckedUrl {
    /// The host of the address, lower case, without brackets and port: the name to resolve.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }
}

impl AddressRule {
    /// The rule for a feed address: https or webcal, no user or password, no private host; a name not in `dns` is taken as public.
    #[must_use]
    pub fn feed() -> Self {
        Self {
            schemes: FEED_SCHEMES,
            hosts: None,
            any_port: true,
        }
    }

    /// The rule for a source entry with the allow-list `hosts`: https only, no user, no port, only listed hosts, every resolved
    /// address public.
    #[must_use]
    pub fn source(hosts: HostList) -> Self {
        Self {
            schemes: SOURCE_SCHEMES,
            hosts: Some(hosts),
            any_port: false,
        }
    }

    /// The text of `url` against the rule (scheme, user, port, host, list, private names and literals).
    ///
    /// # Errors
    /// [`AddressRefusal`]: the word of the first rule broken; never the address.
    pub fn check_url(&self, url: &str) -> Result<CheckedUrl, AddressRefusal> {
        let (scheme, rest) = url.split_once(':').ok_or(AddressRefusal::Scheme)?;
        if !self.schemes.contains(&scheme.to_ascii_lowercase().as_str()) {
            return Err(AddressRefusal::Scheme);
        }
        let rest = rest.strip_prefix("//").ok_or(AddressRefusal::Host)?;
        let auth = rest.split(['/', '?', '#']).next().unwrap_or_default();
        if auth.contains('@') {
            return Err(AddressRefusal::Credentials);
        }
        let (host, after) = match auth.strip_prefix('[') {
            Some(v6) => v6.split_once(']').unwrap_or((v6, "")),
            None => auth.split_once(':').map_or((auth, ""), |(h, p)| (h, p)),
        };
        let named_port = !after.is_empty() || (!auth.starts_with('[') && auth.contains(':'));
        if named_port && !self.any_port {
            return Err(AddressRefusal::Port);
        }
        if host.is_empty() {
            return Err(AddressRefusal::Host);
        }
        let lower = host.to_ascii_lowercase();
        if self.hosts.as_ref().is_some_and(|h| !h.contains(&lower)) {
            return Err(AddressRefusal::OffList);
        }
        let named = lower == "localhost"
            || [".localhost", ".local", ".internal", ".lan"]
                .iter()
                .any(|s| lower.ends_with(s));
        let literal_private = lower.parse::<IpAddr>().is_ok_and(|ip| !is_global(ip));
        if named || literal_private {
            return Err(AddressRefusal::Private);
        }
        Ok(CheckedUrl { host: lower })
    }

    /// EVERY address the host resolved to: one private, loopback or link-local address among them refuses the host (M-c).
    ///
    /// # Errors
    /// [`AddressRefusal::Private`], or [`AddressRefusal::Unresolved`] for a source host with no address at all.
    pub fn check_addresses(&self, addresses: &[IpAddr]) -> Result<(), AddressRefusal> {
        if addresses.iter().any(|ip| !is_global(*ip)) {
            return Err(AddressRefusal::Private);
        }
        if addresses.is_empty() && self.hosts.is_some() {
            return Err(AddressRefusal::Unresolved);
        }
        Ok(())
    }

    /// The text and then the addresses `lookup` gives for the host: the whole check of one hop (the first address and every redirect).
    ///
    /// # Errors
    /// [`AddressRefusal`]: see [`AddressRule::check_url`] and [`AddressRule::check_addresses`].
    pub fn check<L>(&self, url: &str, lookup: L) -> Result<CheckedUrl, AddressRefusal>
    where
        L: FnOnce(&str) -> Vec<IpAddr>,
    {
        let checked = self.check_url(url)?;
        self.check_addresses(&lookup(checked.host()))?;
        Ok(checked)
    }
}
