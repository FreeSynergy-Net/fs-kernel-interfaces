# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.8.8

- Changed (AI-written, Claude Sonnet 5.5): the minimum of `fs-kernel-types` is 0.2.6 (raised for the whole workspace). No API change.

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types and fs-kernel-types-conformance instead of the retired fs-conformance (no API change).

## 0.8.6

- New crate, additive beside the existing contract crates (written with AI help, Claude Sonnet 5.5, worker): the trait
  `WeatherSource`, the value objects `Cell`, `Grid`, `TimeWindow`, `WeatherQuantity`, `Vocabulary`, `WeatherCode`, `Reading`,
  `Sample`, `Attribution`, `Forecast`, `Refused`, the codes `SourceRefusal` and `ForecastProblem`, the conformance kit (feature
  `kit`) and a fake source with sample data (feature `fake`). Working version, only lightly tested, may change.
