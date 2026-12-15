//! The fake answers from its sample data and reads other data of the same shape.

mod common;

use common::{cell, now, window};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_weather_source::fake::{DataProblem, FakeSource};
use fs_kernel_weather_source::{Forecast, SourceRefusal, WeatherQuantity, WeatherSource};

fn ask(fake: &FakeSource, from: &str, to: &str) -> Result<Forecast, SourceRefusal> {
    now(fake.forecast(&cell(52.5, 7.2), &window(from, to))).map_err(|r| r.reason())
}

#[test]
fn it_answers_the_samples_of_the_window_in_the_units_of_its_vocabulary() {
    let fake = FakeSource::sample();
    let forecast = ask(&fake, "2026-01-01T00:00:00Z", "2026-01-01T06:00:00Z").unwrap();
    assert_eq!(forecast.samples().len(), 2);
    let temperature = WeatherQuantity::parse("air_temperature").unwrap();
    let first = forecast.samples()[0].measure_of(&temperature).unwrap();
    assert_eq!(first.to_parts(), ("2.5".to_owned(), "ucum:Cel".to_owned()));
    assert_eq!(forecast.samples()[1].code().map(|c| c.wmo()), Some(61));
}

#[test]
fn it_refuses_with_the_named_reason() {
    let fake = FakeSource::sample();
    let outside = now(fake.forecast(
        &cell(10.0, 100.0),
        &window("2026-01-01T00:00:00Z", "2026-01-01T06:00:00Z"),
    ));
    assert_eq!(outside.unwrap_err().reason(), SourceRefusal::OutOfCoverage);
    let beyond = ask(&fake, "2026-02-01T00:00:00Z", "2026-02-02T00:00:00Z");
    assert_eq!(beyond.unwrap_err(), SourceRefusal::BeyondHorizon);
    let nothing = ask(&fake, "2026-01-01T01:00:00Z", "2026-01-01T02:00:00Z");
    assert_eq!(nothing.unwrap_err(), SourceRefusal::NoData);
}

#[test]
fn nearest_and_freshness_follow_the_forecast() {
    let fake = FakeSource::sample();
    let forecast = ask(&fake, "2026-01-01T00:00:00Z", "2026-01-02T00:00:00Z").unwrap();
    let near = forecast
        .nearest(common::at("2026-01-01T05:00:00Z"))
        .unwrap();
    assert_eq!(near.at(), common::at("2026-01-01T06:00:00Z"));
    assert!(forecast.is_good_at(common::at("2026-01-01T00:30:00Z")));
    assert!(!forecast.is_good_at(forecast.expires()));
}

#[test]
fn bad_sample_data_is_refused_with_a_code() {
    assert_eq!(
        FakeSource::from_toml("nothing").unwrap_err(),
        DataProblem::NotReadable
    );
    let text = include_str!("../data/sample.toml");
    let unknown = text.replace(
        "quantity = \"wind_speed\", value = \"4.2\"",
        "quantity = \"gust\", value = \"4.2\"",
    );
    assert_eq!(
        FakeSource::from_toml(&unknown).unwrap_err(),
        DataProblem::UnknownQuantity
    );
    let unit = text.replace("unit = \"Cel\"", "unit = \"not a unit\"");
    assert_eq!(
        FakeSource::from_toml(&unit).unwrap_err(),
        DataProblem::BadValue
    );
    let twisted = text.replace(
        "at = \"2026-01-01T06:00:00Z\"",
        "at = \"2025-12-31T06:00:00Z\"",
    );
    assert_eq!(
        FakeSource::from_toml(&twisted).unwrap_err(),
        DataProblem::NotAForecast
    );
}
