//! The weather-source trait.
//!
//! Pattern: Strategy - each provider is one object behind this ONE trait.

use async_trait::async_trait;
use fs_kernel_types::ProviderName;

use crate::{Cell, Forecast, Refused, TimeWindow, Vocabulary};

/// Pattern: Strategy - a source that tells the weather at a coarse cell: one object per provider (an adapter over a foreign
/// service), all behind this trait, so they can be swapped and every one runs the same conformance kit.
///
/// A source hears only a [`Cell`] and a [`TimeWindow`]: never a person, a place name or an exact position. It answers a
/// [`Forecast`] whose readings are in the units of its [`Vocabulary`], or a typed [`Refused`]; it never answers a guess.
/// It does no caching and picks no other source (the weather module does); it honours its provider's terms (expiry, rate)
/// itself and reports them in the forecast's expiry and in [`Refused::earliest_retry`].
#[async_trait(?Send)]
pub trait WeatherSource {
    /// The name of this source (a catalog entry, such as `net.met.locationforecast`).
    fn name(&self) -> &ProviderName;

    /// The quantities this source delivers, each in its one unit.
    fn vocabulary(&self) -> &Vocabulary;

    /// The forecast for `at` over `window`.
    ///
    /// # Errors
    /// [`Refused`]: out of coverage, beyond the horizon, no data, rate limited or unavailable.
    async fn forecast(&self, at: &Cell, window: &TimeWindow) -> Result<Forecast, Refused>;
}
