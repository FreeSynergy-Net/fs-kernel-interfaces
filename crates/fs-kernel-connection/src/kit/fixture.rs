//! What an implementor hands the kit.
//!
//! Pattern: Strategy - each implementor supplies its fetcher and the entries to test it with; the rows know no provider.

use fs_kernel_types::Utc;

use super::Scenarios;
use crate::{Ctl, Fetch, HeaderName};

/// Pattern: Strategy - the fetcher under test, the entries of its catalog and the doors the rows need into it.
pub trait Fixture {
    /// The fetcher under test.
    fn fetcher(&self) -> &dyn Fetch;

    /// The entries to ask, one per situation.
    fn scenarios(&self) -> &Scenarios;

    /// The control at `now`: caps that fit the entries (a size cap below the answer of `oversize` and above that of `ok`; a time
    /// cap below the time of `slow`), the limiter admitting.
    fn ctl(&self, now: Utc) -> Ctl;

    /// How many requests went out so far (one per hop, redirects included).
    fn network_calls(&self) -> usize;

    /// The names of the headers of every request that went out so far.
    fn sent_headers(&self) -> Vec<HeaderName>;

    /// Cuts the network (or restores it); while it is cut, only cached answers can be served.
    fn set_offline(&mut self, offline: bool);
}
