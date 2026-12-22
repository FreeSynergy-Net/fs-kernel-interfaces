//! The address rule for feeds and accounts (R7/K4): which addresses a fetch may go to.
//!
//! Pattern: Adapter - the rule itself moved to `fs-kernel-connection` (`AddressRule`, one implementation for every outside
//! address); this keeps the old call shape (`refusal`) for the feed code of this crate.

use std::collections::HashMap;
use std::net::IpAddr;

use fs_kernel_connection::AddressRule;

use crate::draft::{BasicValue, Reference};

/// `None` when the address may be fetched, else the code of the problem (never the address itself).
#[must_use]
pub fn refusal<S: std::hash::BuildHasher>(
    url: &Reference,
    dns: &HashMap<String, IpAddr, S>,
) -> Option<&'static str> {
    AddressRule::feed()
        .check(&url.canonical(), |host| {
            dns.get(host).copied().into_iter().collect()
        })
        .err()
        .map(fs_kernel_connection::AddressRefusal::code)
}
