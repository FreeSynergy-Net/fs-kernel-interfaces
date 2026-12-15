//! The weather-source standard: one trait for "a source that tells the weather at a coarse cell".
//!
//! * [`WeatherSource`] - the trait; each provider is one object behind it. It answers a [`Forecast`] or a typed [`Refused`].
//! * What a source hears: [`Cell`] (a point coarsened to a [`Grid`] with a floor of 0.01 degree) and [`TimeWindow`]. Never a
//!   person, never a place name.
//! * What it answers: [`Forecast`] of [`Sample`]s of [`Reading`]s (a [`WeatherQuantity`] and a `Measure` with a UCUM unit),
//!   an optional [`WeatherCode`] (WMO table 4677), the source's own expiry and an [`Attribution`] (licence key and credit).
//! * [`Vocabulary`] - the quantities a source speaks, each in its one unit; data, not an enum.
//! * [`SourceRefusal`] and [`ForecastProblem`] - stable codes, never sentences.
//! * Feature `kit`: the conformance kit every source must run. Feature `fake`: a fake source over sample data.
//!
//! Deliberately not here: provider HTTP, caching, places, conditions on tasks, alerts (an own standard), observations of
//! the past, notifications, drawing and icons.
//!
//! Pattern: Strategy (sources behind one trait) with Value Objects for everything that crosses it. Deviation: none.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod attribution;
mod cell;
mod forecast;
mod forecast_problem;
mod grid;
mod reading;
mod refused;
mod sample;
mod source;
mod source_refusal;
mod time_window;
mod vocabulary;
mod weather_code;
mod weather_quantity;

#[cfg(feature = "fake")]
pub mod fake;
#[cfg(feature = "kit")]
pub mod kit;

pub use attribution::Attribution;
pub use cell::Cell;
pub use forecast::Forecast;
pub use forecast_problem::ForecastProblem;
pub use grid::Grid;
pub use reading::Reading;
pub use refused::Refused;
pub use sample::Sample;
pub use source::WeatherSource;
pub use source_refusal::SourceRefusal;
pub use time_window::TimeWindow;
pub use vocabulary::Vocabulary;
pub use weather_code::WeatherCode;
pub use weather_quantity::{WEATHER_QUANTITY_MAX, WeatherQuantity};
