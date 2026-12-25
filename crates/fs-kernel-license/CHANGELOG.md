# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Added (AI-written, Claude Sonnet 5.5; card LC-2): `KnownLicenses`, the table of known licenses, as DATA that ships with the crate (`data/known-licenses.toml`, embedded at build time, released and signed with the crate; no runtime setting and no field of any record). 12 rows: CC0-1.0, MIT, ISC, Apache-2.0, Unicode-3.0, CC-BY-4.0, CC-BY-SA-3.0, CC-BY-SA-4.0, ODbL-1.0, CC-BY-NC-4.0, CC-BY-ND-4.0 and `LicenseRef-fs-unstated` (keep-private only). Every row states every column (reproduce, distribute, derive, commercialize, keep_private, duties as a list of words from a closed vocabulary: attribution, share-alike, notice-file, mark-changes), a source (the legal text, or `own:`) and the day it was read; versions are separate rows. A file that does not read (syntax, an unknown or a missing column, a wrong value, a bad id, a duplicate) gives NO rows at all and `KnownLicenses::problem()` names why (nothing known, nothing allowed), never a partly filled table. New dependency `toml` 0.8 (parse only). `commercialize` is a condition on every action (a non-commercial license is denied in a commercial purpose and not-yet without a purpose); keeping a private copy is implied by reproduce and carries no duty; the table is stricter than the licenses in that duties attach to every permitted action. `KnownLicenses::from_text` exists only with the feature `conformance` (test equipment); `bundled()` is the one constructor of a release build. Additive; nothing was released with a table before.

## 0.8.8

- Changed (AI-written, Claude Sonnet 5.5): the minimum of `fs-kernel-types` is 0.2.6 (raised for the whole workspace). No API change.

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types and fs-kernel-types-conformance instead of the retired fs-conformance (no API change).
