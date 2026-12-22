//! The fetch trait.
//!
//! Pattern: Strategy - the one implementation brings internet bytes in; everything else asks it.

use async_trait::async_trait;

use crate::{Ctl, FetchRefusal, Fetched, SourceParams, SourceRef};

/// Pattern: Strategy - the ONE way public internet bytes come in (Rev 5 of the connection contract). An implementation (a later
/// `fs-connection-http`) is the only holder of an HTTP client; every implementation runs the conformance kit of this crate.
///
/// It goes only to the hosts of the entry's allow-list, over https, to addresses that are all public, with no credential, cookie,
/// `Authorization` or `Referer`. It honours the size and time caps before the parser sees a byte, never asks before the source's
/// `Expires`, and offline answers the last cached answer with its age. It parses nothing and decides nothing about the format.
#[async_trait(?Send)]
pub trait Fetch {
    /// The bytes of the entry `entry` for `params`, under the control `ctl`.
    ///
    /// # Errors
    /// [`FetchRefusal`]: a word for why not; never an address, never a byte of the answer.
    async fn fetch(
        &self,
        entry: &SourceRef,
        params: &SourceParams,
        ctl: &Ctl,
    ) -> Result<Fetched, FetchRefusal>;
}
