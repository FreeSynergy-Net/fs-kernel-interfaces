//! The address rule: which addresses a fetch may go to (moved from `fs-events/src/ssrf.rs`, R7/K4, extended by Rev 5 of the
//! connection contract).
//!
//! Pattern: Specification - one pure check (no sockets, no DNS inside: the answer of the resolver is passed in), so the crate
//! compiles for every platform. A real implementation resolves once, checks EVERY address, connects to exactly that checked
//! address and checks every redirect again. The address is parsed once (WHATWG, the `url` crate) and the parsed value travels
//! with the answer.

use std::net::IpAddr;

use url::{Host, Url};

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

/// An address that passed the rule. It CARRIES the parsed [`Url`]: a client builds its request from this value and never parses
/// the text again, so the checker and the client cannot read one text two ways.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedUrl {
    url: Url,
    host: String,
    literal: Option<IpAddr>,
}

impl CheckedUrl {
    /// The host of the address as the carried [`Url`] reports it, lower case, without brackets: the name to resolve.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The checked, parsed address (WHATWG): the one value a client connects with.
    #[must_use]
    pub fn url(&self) -> &Url {
        &self.url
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

    /// The text of `url`, parsed once (WHATWG), against the rule: scheme, user, port, host, list, private names and literals.
    /// A source address must also be ASCII as typed, hold no backslash, and its host must not end in a dot.
    ///
    /// # Errors
    /// [`AddressRefusal`]: the word of the first rule broken; never the address.
    pub fn check_url(&self, url: &str) -> Result<CheckedUrl, AddressRefusal> {
        let (scheme, rest) = url.split_once(':').ok_or(AddressRefusal::Scheme)?;
        let scheme = scheme.to_ascii_lowercase();
        if !self.schemes.contains(&scheme.as_str()) {
            return Err(AddressRefusal::Scheme);
        }
        let rest = rest.strip_prefix("//").ok_or(AddressRefusal::Host)?;
        // A parser reads `/` and `\` alike in the authority; text that starts with an empty authority is no address.
        if rest.starts_with(['/', '\\']) || (self.hosts.is_some() && url.contains('\\')) {
            return Err(AddressRefusal::Host);
        }
        if self.hosts.is_some() && !url.is_ascii() {
            return Err(AddressRefusal::Host);
        }
        // `webcal` is https: the carried address is the https one.
        let scheme = if scheme == "webcal" {
            "https"
        } else {
            scheme.as_str()
        };
        let parsed = Url::parse(&format!("{scheme}://{rest}")).map_err(|_| AddressRefusal::Host)?;
        if !parsed.username().is_empty() || parsed.password().is_some() {
            return Err(AddressRefusal::Credentials);
        }
        if parsed.port().is_some() && !self.any_port {
            return Err(AddressRefusal::Port);
        }
        let (host, literal) = match parsed.host() {
            Some(Host::Domain(d)) => (d.to_owned(), None),
            Some(Host::Ipv4(a)) => (a.to_string(), Some(IpAddr::V4(a))),
            Some(Host::Ipv6(a)) => (a.to_string(), Some(IpAddr::V6(a))),
            None => return Err(AddressRefusal::Host),
        };
        if host.is_empty() || (self.hosts.is_some() && host.ends_with('.')) {
            return Err(AddressRefusal::Host);
        }
        if self.hosts.as_ref().is_some_and(|h| !h.contains(&host)) {
            return Err(AddressRefusal::OffList);
        }
        let named = host == "localhost"
            || [".localhost", ".local", ".internal", ".lan"]
                .iter()
                .any(|s| host.ends_with(s));
        if named || literal.is_some_and(|ip| !is_global(ip)) {
            return Err(AddressRefusal::Private);
        }
        Ok(CheckedUrl {
            url: parsed,
            host,
            literal,
        })
    }

    /// EVERY address the host resolved to: one private, loopback or link-local address among them refuses the host (M-c), and
    /// NO address at all refuses it too: a fetch never connects without a checked address, under any rule.
    ///
    /// # Errors
    /// [`AddressRefusal::Private`], or [`AddressRefusal::Unresolved`] for an empty resolution.
    pub fn check_addresses(&self, addresses: &[IpAddr]) -> Result<(), AddressRefusal> {
        if addresses.iter().any(|ip| !is_global(*ip)) {
            return Err(AddressRefusal::Private);
        }
        if addresses.is_empty() {
            return Err(AddressRefusal::Unresolved);
        }
        Ok(())
    }

    /// The text, then the addresses of the host (an IP literal is its own address; a name goes to `lookup`): the whole check of one
    /// hop (the first address and every redirect).
    ///
    /// # Errors
    /// [`AddressRefusal`]: see [`AddressRule::check_url`] and [`AddressRule::check_addresses`].
    pub fn check<L>(&self, url: &str, lookup: L) -> Result<CheckedUrl, AddressRefusal>
    where
        L: FnOnce(&str) -> Vec<IpAddr>,
    {
        let checked = self.check_url(url)?;
        let addresses = checked
            .literal
            .map_or_else(|| lookup(checked.host()), |ip| vec![ip]);
        self.check_addresses(&addresses)?;
        Ok(checked)
    }
}
