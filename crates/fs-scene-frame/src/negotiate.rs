//! Which transport two sides use.

use crate::TransportId;

/// The first transport of the host's list (`accepted`, best first) that the engine can export too. The host's order wins because
/// the host knows what its toolkit draws cheapest.
#[must_use]
pub fn pick_transport(exports: &[TransportId], accepted: &[TransportId]) -> Option<TransportId> {
    accepted.iter().find(|id| exports.contains(id)).cloned()
}
