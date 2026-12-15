//! The source contract: a directory (or any place) is one kind of feed.
//!
//! Pattern: Observer + Strategy - a [`SourceFeed`] reads a place and tells a [`FeedSink`] a [`FeedRound`]; the
//! registry/catalog of the kind applies it through its own `Exchange`. The implementation (a directory watch) is not
//! here: it lives in a lib of its own and must pass the kit `conformance::run_feed`.
//!
//! Deliberately NOT here: reading any file format, validating an object (the kind's reader does), any watch crate.

mod door;
mod grants;
mod notice;
mod place;
mod round;
mod sink;
mod source_feed;
mod watching;

pub use door::attach;
pub use grants::Grants;
pub use notice::{ImportNotice, KeptLastGood};
pub use place::PlaceName;
pub use round::FeedRound;
pub use sink::FeedSink;
pub use source_feed::{PERMIT_PROFILE, PLACE_OUTSIDE, SourceFeed, WATCH_NOT_SERVED};
pub use watching::Watching;
