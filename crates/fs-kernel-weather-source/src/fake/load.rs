//! Reading the sample file into objects.
//!
//! Pattern: Adapter - text in, objects out; every check happens here, once.

use fs_kernel_license::LicenseKey;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{
    BasicValue, Decimal, GeoPoint, Measure, MultilineText, ProviderName, Translated, UnitRef, Utc,
};

use super::DataProblem;
use super::area::Area;
use super::raw::{RawCoverage, RawData, RawReading, RawSample};
use crate::{Attribution, Reading, Sample, TimeWindow, Vocabulary, WeatherCode, WeatherQuantity};

/// Everything the fake holds, as objects.
pub(super) struct Loaded {
    pub name: ProviderName,
    pub vocabulary: Vocabulary,
    pub attribution: Attribution,
    pub area: Area,
    pub issued: Utc,
    pub expires: Utc,
    pub horizon: Utc,
    pub samples: Vec<Sample>,
}

fn bad<T, E>(result: Result<T, E>) -> Result<T, DataProblem> {
    result.map_err(|_| DataProblem::BadValue)
}

fn point(lat: &str, lon: &str) -> Result<GeoPoint, DataProblem> {
    let (lat, lon) = (bad(lat.parse::<f64>())?, bad(lon.parse::<f64>())?);
    bad(GeoPoint::from_lat_lon(lat, lon))
}

fn area(raw: &RawCoverage) -> Result<Area, DataProblem> {
    Ok(Area::between(
        point(&raw.south, &raw.west)?,
        point(&raw.north, &raw.east)?,
    ))
}

fn reading(raw: &RawReading, vocabulary: &Vocabulary) -> Result<Reading, DataProblem> {
    let quantity = bad(WeatherQuantity::parse(&raw.quantity))?;
    let unit = vocabulary
        .unit_of(&quantity)
        .ok_or(DataProblem::UnknownQuantity)?;
    let value = bad(Decimal::parse(&raw.value))?;
    Ok(Reading::new(quantity, Measure::new(value, unit.clone())))
}

fn sample(raw: &RawSample, vocabulary: &Vocabulary) -> Result<Sample, DataProblem> {
    let readings = raw
        .readings
        .iter()
        .map(|r| reading(r, vocabulary))
        .collect::<Result<Vec<_>, _>>()?;
    let code = raw
        .code
        .map(WeatherCode::from_wmo)
        .transpose()
        .map_err(|_| DataProblem::BadValue)?;
    let at = bad(Utc::parse(&raw.at))?;
    Sample::new(at, readings, code).map_err(|_| DataProblem::NotAForecast)
}

/// Read the sample file.
pub(super) fn load(text: &str) -> Result<Loaded, DataProblem> {
    let raw: RawData = toml::from_str(text).map_err(|_| DataProblem::NotReadable)?;
    let mut vocabulary = Vocabulary::new();
    for q in &raw.quantity {
        vocabulary = vocabulary.with(
            bad(WeatherQuantity::parse(&q.name))?,
            bad(UnitRef::ucum(&q.unit))?,
        );
    }
    let samples = raw
        .sample
        .iter()
        .map(|s| sample(s, &vocabulary))
        .collect::<Result<Vec<_>, _>>()?;
    if samples.windows(2).any(|pair| pair[0].at() >= pair[1].at()) {
        return Err(DataProblem::NotAForecast);
    }
    let credit = Translated::plain(bad(MultilineText::parse(&raw.credit))?);
    let issued = bad(Utc::parse(&raw.issued))?;
    let expires = bad(Utc::parse(&raw.expires))?;
    // a window is two ordered instants: reuse its check for issued/expires/horizon order
    bad(TimeWindow::new(issued, expires))?;
    Ok(Loaded {
        name: bad(ProviderName::parse(&raw.source))?,
        vocabulary,
        attribution: Attribution::new(bad(LicenseKey::parse(&raw.license))?, credit),
        area: area(&raw.coverage)?,
        issued,
        expires,
        horizon: bad(Utc::parse(&raw.horizon))?,
        samples,
    })
}
