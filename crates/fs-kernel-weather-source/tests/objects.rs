//! The value objects: valid on construction, honest about their limits.

mod common;

use common::{at, cell, window};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{Decimal, GeoPoint, Measure, TypeProblem, UnitRef};
use fs_kernel_weather_source::{
    ForecastProblem, Grid, Reading, Sample, WeatherCode, WeatherQuantity,
};

fn quantity(name: &str) -> WeatherQuantity {
    WeatherQuantity::parse(name).expect("a quantity")
}

fn celsius(value: &str) -> Measure {
    Measure::new(
        Decimal::parse(value).expect("a number"),
        UnitRef::ucum("Cel").expect("a unit"),
    )
}

#[test]
fn the_grid_has_a_floor_and_a_ceiling() {
    assert_eq!(Grid::of_hundredths(0), Err(TypeProblem::OutOfRange));
    assert!(Grid::of_hundredths(1).is_ok());
    assert!(Grid::of_hundredths(1000).is_ok());
    assert_eq!(Grid::of_hundredths(1001), Err(TypeProblem::OutOfRange));
    let (fine, coarse) = (
        Grid::of_hundredths(1).unwrap(),
        Grid::of_hundredths(10).unwrap(),
    );
    assert!(coarse.is_at_least_as_coarse_as(&fine));
    assert!(!fine.is_at_least_as_coarse_as(&coarse));
}

#[test]
fn two_points_in_one_square_are_one_cell_and_the_exact_place_is_gone() {
    assert_eq!(cell(52.51, 7.21), cell(52.59, 7.29));
    assert_ne!(cell(52.51, 7.21), cell(52.61, 7.21));
    let middle = cell(52.51, 7.21).centre().unwrap();
    assert!((middle.lat() - 52.55).abs() < 1e-9 && (middle.lon() - 7.25).abs() < 1e-9);
    assert_eq!(middle.alt(), None);
}

#[test]
fn negative_degrees_fall_into_the_cell_below_and_the_poles_stay_valid() {
    assert_eq!(cell(-0.01, -0.01), cell(-0.09, -0.09));
    assert_ne!(cell(-0.01, 0.01), cell(0.01, 0.01));
    let pole = Grid::of_hundredths(1000).unwrap();
    let top = cell(90.0, 179.99);
    assert!(Grid::of_hundredths(10).is_ok());
    let at_pole =
        fs_kernel_weather_source::Cell::of(&GeoPoint::from_lat_lon(90.0, 179.99).unwrap(), pole);
    assert!(at_pole.centre().is_ok() && top.centre().is_ok());
}

#[test]
fn a_window_keeps_its_order() {
    let w = window("2026-01-01T00:00:00Z", "2026-01-01T12:00:00Z");
    assert!(w.contains(at("2026-01-01T00:00:00Z")) && w.contains(at("2026-01-01T12:00:00Z")));
    assert!(!w.contains(at("2026-01-01T12:00:01Z")));
    let back = fs_kernel_weather_source::TimeWindow::new(w.to(), w.from());
    assert_eq!(back, Err(TypeProblem::OutOfRange));
}

#[test]
fn a_quantity_name_is_checked_once() {
    assert!(WeatherQuantity::parse("air_temperature").is_ok());
    for bad in [
        "",
        "Air",
        "air__temperature",
        "air_",
        "1air",
        "air-temperature",
    ] {
        assert!(WeatherQuantity::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_wmo_code_is_in_its_table() {
    assert_eq!(WeatherCode::from_wmo(99).unwrap().wmo(), 99);
    assert_eq!(WeatherCode::from_wmo(100), Err(TypeProblem::OutOfRange));
}

#[test]
fn a_sample_says_something_and_names_a_quantity_once() {
    let t = at("2026-01-01T00:00:00Z");
    assert_eq!(
        Sample::new(t, vec![], None),
        Err(ForecastProblem::EmptySample)
    );
    let twice = vec![
        Reading::new(quantity("air_temperature"), celsius("1")),
        Reading::new(quantity("air_temperature"), celsius("2")),
    ];
    assert_eq!(
        Sample::new(t, twice, None),
        Err(ForecastProblem::DuplicateQuantity)
    );
    let code_only = Sample::new(t, vec![], Some(WeatherCode::from_wmo(3).unwrap()));
    assert!(code_only.is_ok());
}
