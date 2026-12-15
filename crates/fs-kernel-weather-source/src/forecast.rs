//! What a source answers.
//!
//! Pattern: Value Object - a forecast of one cell, ordered, dated, attributed and with its expiry.

use fs_kernel_types::{ProviderName, Utc};

use crate::{Attribution, Cell, ForecastProblem, Sample, TimeWindow};

/// Pattern: Value Object - the samples a source gave for one [`Cell`], in strictly rising time, with who gave them
/// ([`ProviderName`]), when they were issued and when they stop being good (the source's own expiry, which a cache must
/// honour), and the [`Attribution`] to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forecast {
    source: ProviderName,
    cell: Cell,
    issued: Utc,
    expires: Utc,
    attribution: Attribution,
    samples: Vec<Sample>,
}

impl Forecast {
    /// A forecast.
    ///
    /// # Errors
    /// `NoSamples`, `OutOfOrder` (not strictly rising), `ExpiresBeforeIssued`.
    pub fn new(
        source: ProviderName,
        cell: Cell,
        issued: Utc,
        expires: Utc,
        attribution: Attribution,
        samples: Vec<Sample>,
    ) -> Result<Self, ForecastProblem> {
        if samples.is_empty() {
            return Err(ForecastProblem::NoSamples);
        }
        if samples.windows(2).any(|pair| pair[0].at() >= pair[1].at()) {
            return Err(ForecastProblem::OutOfOrder);
        }
        if expires < issued {
            return Err(ForecastProblem::ExpiresBeforeIssued);
        }
        Ok(Self {
            source,
            cell,
            issued,
            expires,
            attribution,
            samples,
        })
    }

    /// Who gave it.
    #[must_use]
    pub fn source(&self) -> &ProviderName {
        &self.source
    }

    /// The cell it is about.
    #[must_use]
    pub fn cell(&self) -> &Cell {
        &self.cell
    }

    /// When the source issued it.
    #[must_use]
    pub fn issued(&self) -> Utc {
        self.issued
    }

    /// When it stops being good.
    #[must_use]
    pub fn expires(&self) -> Utc {
        self.expires
    }

    /// Whether it is still good at `instant`.
    #[must_use]
    pub fn is_good_at(&self, instant: Utc) -> bool {
        instant < self.expires
    }

    /// The attribution to show.
    #[must_use]
    pub fn attribution(&self) -> &Attribution {
        &self.attribution
    }

    /// All samples, earliest first.
    #[must_use]
    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }

    /// The samples inside `window`.
    pub fn within<'a>(&'a self, window: &'a TimeWindow) -> impl Iterator<Item = &'a Sample> {
        self.samples.iter().filter(|s| window.contains(s.at()))
    }

    /// The sample closest to `instant` (the earlier one when two are equally close).
    #[must_use]
    pub fn nearest(&self, instant: Utc) -> Option<&Sample> {
        self.samples
            .iter()
            .min_by_key(|s| s.at().millis().abs_diff(instant.millis()))
    }
}
