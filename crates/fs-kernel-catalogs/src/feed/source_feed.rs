//! The feed of a kind.
//!
//! Pattern: Observer + Strategy - one object per kind of source (`directory` is the first); it reads a place and tells a
//! sink what changed.

use fs_kernel_decision::ReasonCode;

use super::{FeedRound, FeedSink, Grants, ImportNotice, PlaceName, Watching};
use crate::registry::Keyed;
use crate::{CatalogError, CatalogKind, Source};

/// The code of a place outside the person's places and the install's: a feed refuses it (floor 3).
pub const PLACE_OUTSIDE: ReasonCode = ReasonCode::fixed("place.outside");

/// The code of a file that is a permit profile: a feed never imports one (floor 2).
pub const PERMIT_PROFILE: ReasonCode = ReasonCode::fixed("feed.permit-profile");

/// The text of "this kind of feed has no watch": the host scans it on a timer from data.
pub const WATCH_NOT_SERVED: &str = "watch not served";

/// Pattern: Observer + Strategy - one object per kind of source: reads one place ([`Source`]) and tells what changed.
///
/// Floors (code, not data; the kit runs them for every kind of feed): (1) nothing loaded from a feed widens a right: a
/// feed is attached only to a kind that [`grants nothing`](Grants::Nothing); (2) permit profiles are NEVER imported (they
/// come only through the door); (3) only places of the person or the install are read; any other is refused with
/// [`PLACE_OUTSIDE`].
pub trait SourceFeed: Keyed + Send + Sync {
    /// The place it reads.
    fn source(&self) -> &Source;

    /// One full read now; the watch only decides WHEN to scan. Idempotent: two scans without a change give an empty delta.
    fn scan(&self) -> FeedRound;

    /// Watches the place and tells `tell` after each round.
    ///
    /// # Errors
    /// [`CatalogError::Failed`] with [`WATCH_NOT_SERVED`] (the default): the host scans on a timer from data.
    fn watch(&self, _tell: &dyn FeedSink) -> Result<Watching, CatalogError> {
        Err(CatalogError::Failed(WATCH_NOT_SERVED.to_owned()))
    }

    /// The feed's own say on attaching to `kind`: it may only NARROW. The door is [`attach`](super::attach), a free
    /// function that asks the kind first and cannot be overridden; hosts call the door, not this. The default repeats the
    /// kind's answer, and the kit demands that every feed does (a feed that says yes to a kind that grants fails).
    ///
    /// # Errors
    /// [`ImportNotice::Widening`] when the kind grants something.
    fn attach_to(&self, kind: &dyn CatalogKind) -> Result<(), ImportNotice> {
        match kind.grants() {
            Grants::Nothing => Ok(()),
            _ => Err(ImportNotice::Widening {
                place: PlaceName::of_source(self.source()),
            }),
        }
    }
}
