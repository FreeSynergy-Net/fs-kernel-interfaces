//! The door of floor 1: nothing loaded from a feed widens a right.
//!
//! Pattern: Facade (a door that is a free function, so no implementor can override it) - the one place that asks the KIND
//! whether it grants, before the feed may say anything.

use super::{Grants, ImportNotice, PlaceName, SourceFeed};
use crate::CatalogKind;

/// Floor 1, the door: attaches `feed` to `kind`. The kind is asked FIRST and by this function, which no feed can override:
/// a kind that grants something (the default of a kind, and any future answer) is refused with [`ImportNotice::Widening`].
/// Then the feed's own [`SourceFeed::attach_to`] may refuse more; it can never allow what the door refused. Hosts call
/// this, never the trait method.
///
/// # Errors
/// [`ImportNotice::Widening`] when the kind grants something; otherwise whatever the feed's own check says.
pub fn attach(feed: &dyn SourceFeed, kind: &dyn CatalogKind) -> Result<(), ImportNotice> {
    match kind.grants() {
        Grants::Nothing => feed.attach_to(kind),
        _ => Err(ImportNotice::Widening {
            place: PlaceName::of_source(feed.source()),
        }),
    }
}
