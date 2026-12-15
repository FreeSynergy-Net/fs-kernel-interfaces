# fs-kernel-weather-source

The weather-source standard of FreeSynergy: one trait for "a source that tells the weather at a coarse cell".

Written with AI help (Claude Sonnet 5.5, worker); working version, only lightly tested, may change.

## What it is

- `WeatherSource`: the trait. Each provider is one object behind it (an adapter over a foreign service), so sources can be
  swapped and every one runs the same conformance kit. It answers a `Forecast` or a typed `Refused`.
- What a source hears: a `Cell` (a point coarsened to a `Grid`; the finest grid is 0.01 degree, a floor no setting may go under)
  and a `TimeWindow`. Never a person, a place name or an exact position.
- What it answers: a `Forecast` of `Sample`s of `Reading`s. A reading is a `WeatherQuantity` (a CF standard name such as
  `air_temperature`) and a `Measure` (an exact decimal with a UCUM unit from `fs-kernel-types`). A sample may carry a `WeatherCode`
  (WMO table 4677). The forecast carries the source's own expiry and an `Attribution` (a licence key and a credit line).
- `Vocabulary`: which quantities a source speaks, each in its one unit. It is data, not an enum.
- `SourceRefusal` and `ForecastProblem`: stable codes, never sentences.

## Features

- `kit`: the conformance kit (`kit::WeatherSourceSuite`, rows W2 to W9). Run it with a `kit::Fixture` of your source.
- `fake`: `fake::FakeSource`, a source over sample data (`data/sample.toml`: invented values, not a real forecast). Use it to
  test programs and modules without a network.

## What is deliberately not here

Provider HTTP, caching, places, weather conditions on tasks, official alerts, observations of the past, notifications, icons.

## Licence

MIT OR Apache-2.0.
