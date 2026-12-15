//! The kit over the fake and over sources that each break one row.

mod common;

use async_trait::async_trait;
use common::{Bench, bench, fake_bench, now};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{Decimal, Measure, ProviderName, UnitRef};
use fs_kernel_weather_source::fake::FakeSource;
use fs_kernel_weather_source::kit::{self, Options, Report, RuleId, WeatherSourceSuite, run};
use fs_kernel_weather_source::{
    Cell, Forecast, Reading, Refused, Sample, SourceRefusal, TimeWindow, Vocabulary, WeatherSource,
};

/// The fake, with one thing changed on the way out.
enum Fault {
    OtherSource,
    OtherCell,
    Fahrenheit,
    EverywhereAnswered,
    AlwaysAnswered,
    SamplesBeyondWindow,
    StaleOnArrival,
    Changing(std::cell::Cell<i64>),
}

struct Broken {
    fake: FakeSource,
    other: ProviderName,
    fault: Fault,
}

fn broken(fault: Fault) -> Bench<Broken> {
    bench(Broken {
        fake: FakeSource::sample(),
        other: ProviderName::parse("someone.else").unwrap(),
        fault,
    })
}

#[async_trait(?Send)]
impl WeatherSource for Broken {
    fn name(&self) -> &ProviderName {
        self.fake.name()
    }

    fn vocabulary(&self) -> &Vocabulary {
        self.fake.vocabulary()
    }

    async fn forecast(&self, at: &Cell, window: &TimeWindow) -> Result<Forecast, Refused> {
        let (first, last) = (self.fake.first_sample_at().unwrap(), self.fake.horizon());
        let beyond = window.from() > last;
        let all = TimeWindow::new(first, last).unwrap();
        let ask = match self.fault {
            Fault::SamplesBeyondWindow if !beyond => TimeWindow::new(window.from(), last).unwrap(),
            Fault::AlwaysAnswered if beyond => all,
            _ => *window,
        };
        let near = common::cell(52.5, 7.2);
        let at = if matches!(self.fault, Fault::EverywhereAnswered) {
            &near
        } else {
            at
        };
        let good = self.fake.forecast(at, &ask).await?;
        Ok(self.tamper(&good, at))
    }
}

impl Broken {
    fn tamper(&self, good: &Forecast, at: &Cell) -> Forecast {
        let (mut source, mut cell) = (good.source().clone(), *good.cell());
        let (mut issued, mut expires) = (good.issued(), good.expires());
        let mut samples = good.samples().to_vec();
        match &self.fault {
            Fault::OtherSource => source = self.other.clone(),
            Fault::OtherCell => cell = common::cell(1.0, 1.0),
            Fault::Fahrenheit => samples = samples.iter().map(fahrenheit).collect(),
            Fault::StaleOnArrival => expires = issued,
            Fault::Changing(n) => {
                n.set(n.get() + 1);
                issued = fs_kernel_types::Utc::from_millis(issued.millis() + n.get());
                expires = fs_kernel_types::Utc::from_millis(expires.millis() + n.get());
            }
            _ => cell = *at,
        }
        Forecast::new(
            source,
            cell,
            issued,
            expires,
            good.attribution().clone(),
            samples,
        )
        .expect("still a forecast")
    }
}

fn fahrenheit(sample: &Sample) -> Sample {
    let readings = sample
        .readings()
        .iter()
        .map(|r| {
            let unit = UnitRef::ucum("[degF]").unwrap();
            let is_temperature = r.quantity().as_str() == "air_temperature";
            let measure = if is_temperature {
                Measure::new(Decimal::from_i64(36), unit)
            } else {
                r.measure().clone()
            };
            Reading::new(r.quantity().clone(), measure)
        })
        .collect();
    Sample::new(sample.at(), readings, sample.code()).unwrap()
}

fn report(mut fixture: impl kit::Fixture) -> Report {
    now(run(&WeatherSourceSuite, &mut fixture, &Options::default()))
}

fn failed(report: &Report) -> Vec<RuleId> {
    report.failures.iter().map(|f| f.rule).collect()
}

#[test]
fn the_fake_passes_every_row() {
    let report = report(fake_bench());
    assert_eq!(failed(&report), []);
    assert_eq!(report.checked, 8);
    assert_eq!(report.skipped.len(), 0);
}

#[test]
fn a_source_naming_another_is_caught() {
    assert_eq!(failed(&report(broken(Fault::OtherSource))), [kit::NAMED]);
}

#[test]
fn a_forecast_about_another_cell_is_caught() {
    assert_eq!(failed(&report(broken(Fault::OtherCell))), [kit::CELL_ECHO]);
}

#[test]
fn a_reading_in_another_unit_is_caught() {
    assert_eq!(failed(&report(broken(Fault::Fahrenheit))), [kit::UNITS]);
}

#[test]
fn samples_beyond_the_window_are_caught() {
    assert_eq!(
        failed(&report(broken(Fault::SamplesBeyondWindow))),
        [kit::IN_WINDOW]
    );
}

#[test]
fn a_forecast_stale_on_arrival_is_caught() {
    assert_eq!(failed(&report(broken(Fault::StaleOnArrival))), [kit::FRESH]);
}

#[test]
fn a_changing_answer_is_caught() {
    let fault = Fault::Changing(std::cell::Cell::new(0));
    assert_eq!(failed(&report(broken(fault))), [kit::DETERMINISTIC]);
}

#[test]
fn a_source_that_answers_everywhere_is_caught_at_the_edge() {
    let rows = failed(&report(broken(Fault::EverywhereAnswered)));
    assert!(rows.contains(&kit::OUTSIDE_COVERAGE), "{rows:?}");
}

#[test]
fn a_source_that_answers_beyond_its_horizon_is_caught() {
    let rows = failed(&report(broken(Fault::AlwaysAnswered)));
    assert!(rows.contains(&kit::BEYOND_HORIZON), "{rows:?}");
}

#[test]
fn a_source_that_refuses_the_covered_ask_fails_every_row_it_needs() {
    struct Nothing(Vocabulary, ProviderName);
    #[async_trait(?Send)]
    impl WeatherSource for Nothing {
        fn name(&self) -> &ProviderName {
            &self.1
        }
        fn vocabulary(&self) -> &Vocabulary {
            &self.0
        }
        async fn forecast(&self, _: &Cell, _: &TimeWindow) -> Result<Forecast, Refused> {
            Err(Refused::because(SourceRefusal::Unavailable))
        }
    }
    let name = ProviderName::parse("down").unwrap();
    let report = report(bench(Nothing(Vocabulary::new(), name)));
    assert!(failed(&report).contains(&kit::NAMED));
    assert!(
        report
            .failures
            .iter()
            .any(|f| f.code.name == "answer-refused")
    );
}

#[test]
fn a_fixture_without_edges_fails_unless_the_run_is_partial() {
    struct NoEdges(Bench<FakeSource>);
    impl kit::Fixture for NoEdges {
        fn source(&self) -> &dyn WeatherSource {
            self.0.source()
        }
        fn covered_cell(&self) -> &Cell {
            self.0.covered_cell()
        }
        fn answered_window(&self) -> &TimeWindow {
            self.0.answered_window()
        }
        fn uncovered_cell(&self) -> Option<&Cell> {
            None
        }
        fn window_beyond_horizon(&self) -> Option<&TimeWindow> {
            None
        }
    }
    let strict = report(NoEdges(fake_bench()));
    assert_eq!(
        failed(&strict),
        [kit::OUTSIDE_COVERAGE, kit::BEYOND_HORIZON]
    );
    let mut fixture = NoEdges(fake_bench());
    let options = Options {
        partial: true,
        ..Options::default()
    };
    let partial = now(run(&WeatherSourceSuite, &mut fixture, &options));
    assert_eq!(failed(&partial), []);
    assert_eq!(partial.skipped.len(), 2);
}
