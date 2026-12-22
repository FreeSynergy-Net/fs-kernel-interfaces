//! The allow-list of hosts of one entry.
//!
//! Pattern: Value Object - plain host names only, checked once at construction (parse, don't validate).

use std::net::IpAddr;

use crate::HostListProblem;

/// The longest host name, in bytes (RFC 1035).
const HOST_MAX: usize = 253;

/// Pattern: Value Object - the hosts a source entry may go to (M-a, M-f): lower-case plain host names, no wildcard, no IP literal,
/// no port. A host not in the list is never fetched from, also not after a redirect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostList(Vec<String>);

impl HostList {
    /// The list of `names`.
    ///
    /// # Errors
    /// [`HostListProblem`]: the list is empty, a name is a wildcard, an IP address, not a plain name, or not a host name.
    pub fn new<I, S>(names: I) -> Result<Self, HostListProblem>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let hosts = names
            .into_iter()
            .map(|n| plain(n.as_ref()))
            .collect::<Result<Vec<_>, _>>()?;
        if hosts.is_empty() {
            return Err(HostListProblem::Empty);
        }
        Ok(Self(hosts))
    }

    /// Whether `host` (any case) is in the list.
    #[must_use]
    pub fn contains(&self, host: &str) -> bool {
        let lower = host.to_ascii_lowercase();
        self.0.contains(&lower)
    }

    /// The names, lower case.
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.0
    }
}

fn plain(name: &str) -> Result<String, HostListProblem> {
    if name.contains('*') {
        return Err(HostListProblem::Wildcard);
    }
    if name.parse::<IpAddr>().is_ok() || name.starts_with('[') {
        return Err(HostListProblem::IpLiteral);
    }
    if name.contains([':', '@', '/', '?', '#', ' ']) {
        return Err(HostListProblem::NotAPlainName);
    }
    let lower = name.to_ascii_lowercase();
    let label = |l: &str| {
        !l.is_empty()
            && l.len() <= 63
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    if lower.len() > HOST_MAX || !lower.contains('.') || !lower.split('.').all(label) {
        return Err(HostListProblem::BadName);
    }
    Ok(lower)
}
