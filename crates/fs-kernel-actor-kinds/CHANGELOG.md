# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

Added (additive; AI-written, Claude Sonnet 5.5, c6): consent proof types in the module `consent`: `ConsentRecord`, `ConsentAsk` with the pure `ConsentRecord::matches`, `ProofId`, `ArgsDigest` with the one digest function `ArgsDigest::of` and `ArgPart`, `ConsentRefusal` (codes `consent-missing`, `consent-mismatch`, `consent-spent`, `consent-expired`, `consent-standing`), `ConsentLifetime` (default 10 minutes, hard cap 24 hours), `RunName`, `StepName` (`ConsentRecord` has private fields and the one constructor `ConsentRecord::issue`, which computes the expiry from `ConsentLifetime`; `ConsentRecord` and `ConsentAsk` are `non_exhaustive`; `ArgPart::secret` takes a `SecretId`); conformance rows of `conformance::check_consent`. Authenticity and single use stay door state; new dependency `sha2`.

## 0.9.0

Changed (breaking; AI-written, Claude Sonnet 5.5, c6): `Home` is no longer a closed enum but the checked key `HomeKey` (dotted form, e.g. `person`, `group`, `workflow`: the owning module name as the sheets write it, never a repo or package name), because the set of homes grows. `HomeKey::person()` and `HomeKey::group()` carry only the two well-known keys. `ActorKind::home` now returns `Option<HomeKey>`, `ResolvedKind::at_home` takes and `ResolvedKind::home` returns `HomeKey`. Which homes exist is declared by packages and checked by the library behind `KindDirectory`, not here.

Added: `HomeKey`; conformance rows `home-person`, `home-group`, `home-equal`, `home-form`, `home-empty`, `home-long`, `home-character` (`conformance::check_home_keys`).

Removed: the enum `Home` (no alias, no re-export).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
