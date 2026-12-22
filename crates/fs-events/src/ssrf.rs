//! The address rule for feeds and accounts (R7/K4): which addresses a fetch may go to.
//!
//! Pattern: Adapter - the rule itself moved to `fs-kernel-connection` (`AddressRule`, one implementation for every outside
//! address); this keeps the old call shape (`refusal`) for the feed code of this crate.

use std::collections::HashMap;
use std::net::IpAddr;

use fs_kernel_connection::AddressRule;

use crate::draft::{BasicValue, Reference};

/// The address of a name the table does not know: public, so only the listed names are private.
const PUBLIC: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(93, 184, 216, 34));

/// `None` when the address may be fetched, else the code of the problem (never the address itself).
///
/// Fake only: a name the table does not know counts as public. Real fetches use `fs_kernel_connection::AddressRule`.
#[deprecated(
    note = "fake only: unknown names count as public; use fs-kernel-connection's AddressRule"
)]
#[must_use]
pub fn refusal<S: std::hash::BuildHasher>(
    url: &Reference,
    dns: &HashMap<String, IpAddr, S>,
) -> Option<&'static str> {
    AddressRule::feed()
        .check(&url.canonical(), |host| {
            // The fake resolver of the feed code: a name not in the table is public (a stand-in address, the example host).
            vec![dns.get(host).copied().unwrap_or(PUBLIC)]
        })
        .err()
        .map(fs_kernel_connection::AddressRefusal::code)
}
