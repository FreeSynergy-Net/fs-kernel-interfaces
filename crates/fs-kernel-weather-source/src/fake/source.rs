//! The fake weather source.
//!
//! Pattern: Strategy - one more object behind `WeatherSource`; it answers from sample data, never from a network.

use async_trait::async_trait;
use fs_kernel_types::{ProviderName, Utc};

use super::DataProblem;
use super::area::Area;
use super::load::{Loaded, load};
use crate::{
    Attribution, Cell, Forecast, Refused, Sample, SourceRefusal, TimeWindow, Vocabulary,
    WeatherSource,
};

/// The sample file shipped with the crate (invented values, see the file's first lines).
const SAMPLE: &str = include_str!("../../data/sample.toml");

/// Pattern: Strategy - a weather source over fixed sample data: it covers a box, forecasts up to a horizon and answers the
/// samples that fall into the asked window. It stands in for a provider in every test of every program and module.
#[derive(Debug)]
pub struct FakeSource {
    name: ProviderName,
    vocabulary: Vocabulary,
    attribution: Attribution,
    area: Area,
    issued: Utc,
    expires: Utc,
    horizon: Utc,
    samples: Vec<Sample>,
}

impl FakeSource {
    /// The fake over the sample file shipped with the crate.
    ///
    /// # Panics
    /// Never: the shipped file is checked by a test.
    #[must_use]
    pub fn sample() -> Self {
        Self::from_toml(SAMPLE).expect("the shipped sample file is well formed")
    }

    /// A fake over sample data of the same TOML shape.
    ///
    /// # Errors
    /// [`DataProblem`]: the text is not readable, a value is not valid, a quantity is unknown, the samples are no forecast.
    pub fn from_toml(text: &str) -> Result<Self, DataProblem> {
        let Loaded {
            name,
            vocabulary,
            attribution,
            area,
            issued,
            expires,
            horizon,
            samples,
        } = load(text)?;
        Ok(Self {
            name,
            vocabulary,
            attribution,
            area,
            issued,
            expires,
            horizon,
            samples,
        })
    }

    /// The area it covers.
    #[must_use]
    pub fn area(&self) -> &Area {
        &self.area
    }

    /// The last instant it forecasts.
    #[must_use]
    pub fn horizon(&self) -> Utc {
        self.horizon
    }

    /// The first instant it has a sample for.
    #[must_use]
    pub fn first_sample_at(&self) -> Option<Utc> {
        self.samples.first().map(Sample::at)
    }
}

#[async_trait(?Send)]
impl WeatherSource for FakeSource {
    fn name(&self) -> &ProviderName {
        &self.name
    }

    fn vocabulary(&self) -> &Vocabulary {
        &self.vocabulary
    }

    async fn forecast(&self, at: &Cell, window: &TimeWindow) -> Result<Forecast, Refused> {
        if !self.area.covers(at) {
            return Err(Refused::because(SourceRefusal::OutOfCoverage));
        }
        if window.from() > self.horizon {
            return Err(Refused::because(SourceRefusal::BeyondHorizon));
        }
        let inside: Vec<Sample> = self
            .samples
            .iter()
            .filter(|s| window.contains(s.at()))
            .cloned()
            .collect();
        Forecast::new(
            self.name.clone(),
            *at,
            self.issued,
            self.expires,
            self.attribution.clone(),
            inside,
        )
        .map_err(|_| Refused::because(SourceRefusal::NoData))
    }
}
