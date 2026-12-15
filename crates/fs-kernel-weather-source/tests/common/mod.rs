//! Shared test objects: the fake, its asks, and a driver for the kit.
#![allow(dead_code, clippy::missing_panics_doc, clippy::must_use_candidate)]

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_kernel_types::{GeoPoint, Utc};
use fs_kernel_weather_source::fake::FakeSource;
use fs_kernel_weather_source::kit::Fixture;
use fs_kernel_weather_source::{Cell, Grid, TimeWindow, WeatherSource};

pub fn at(text: &str) -> Utc {
    Utc::parse(text).expect("an instant")
}

pub fn cell(lat: f64, lon: f64) -> Cell {
    let point = GeoPoint::from_lat_lon(lat, lon).expect("a point");
    Cell::of(&point, Grid::of_hundredths(10).expect("a grid"))
}

pub fn window(from: &str, to: &str) -> TimeWindow {
    TimeWindow::new(at(from), at(to)).expect("a window")
}

/// The fixture over any source with the fake's asks.
pub struct Bench<S: WeatherSource> {
    pub source: S,
    pub covered: Cell,
    pub answered: TimeWindow,
    pub uncovered: Cell,
    pub beyond: TimeWindow,
}

pub fn bench<S: WeatherSource>(source: S) -> Bench<S> {
    Bench {
        source,
        covered: cell(52.5, 7.2),
        answered: window("2026-01-01T00:00:00Z", "2026-01-01T12:00:00Z"),
        uncovered: cell(10.0, 100.0),
        beyond: window("2026-02-01T00:00:00Z", "2026-02-02T00:00:00Z"),
    }
}

pub fn fake_bench() -> Bench<FakeSource> {
    bench(FakeSource::sample())
}

impl<S: WeatherSource> Fixture for Bench<S> {
    fn source(&self) -> &dyn WeatherSource {
        &self.source
    }

    fn covered_cell(&self) -> &Cell {
        &self.covered
    }

    fn answered_window(&self) -> &TimeWindow {
        &self.answered
    }

    fn uncovered_cell(&self) -> Option<&Cell> {
        Some(&self.uncovered)
    }

    fn window_beyond_horizon(&self) -> Option<&TimeWindow> {
        Some(&self.beyond)
    }
}

pub fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the source is ready at once"),
    }
}
