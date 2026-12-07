//! Pattern: Content Negotiation (RFC 9110, nearest pattern) - the first common offer in the host's order wins; deviation: one pure function, no protocol.
//!
//! Which transport two sides use.

use crate::TransportOffer;

/// The first offer of the host's list (`accepted`, best first) that the engine makes too: same transport AND same device (two
/// offers without a device match; one with and one without never do) and same reach. The host's order wins because the host knows what its
/// toolkit draws cheapest.
#[must_use]
pub fn pick_transport(
    exports: &[TransportOffer],
    accepted: &[TransportOffer],
) -> Option<TransportOffer> {
    accepted
        .iter()
        .find(|offer| exports.contains(offer))
        .cloned()
}
