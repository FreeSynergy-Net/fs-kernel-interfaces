# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Added (AI-written, Claude Sonnet 5.5, c6; paper files.content.get/set): `StorageProvider::replace(id, expect, src, ctl)`: replace the content of a file by its id if its revision (`Entry::etag`, for a file the sha256 of the content as lower hex) is still `expect`. A new trait method with a default (`Unsupported`, `storage.replace`): fails closed. New capability bit `StorageCaps::replace`. ADR 0070 addendum 2026-12-23: this is an edit by id, not a name conflict.
- Added: typed refusal `Error::RevisionConflict { current }` (problem `storage/revision-conflict`, status 409); `Error` is `non_exhaustive`.
- Added: conformance rows `replace.revision-race`, `replace.wrong-revision`, `replace.only-files` (run only for a provider whose caps offer `replace`; `caps.honest` also checks that one without the bit answers `Unsupported`); the fake implements `replace`, four new faults `ReplaceIgnoresRevision`, `ReplaceWrongCurrent`, `ReplaceWritesFirst`, `ReplaceAnyKind`. The fake's file etag is now the sha256 hex of the content (was a counter).
- Note for the release: `StorageCaps` has only public fields and no `non_exhaustive`, so the new field `replace` breaks code that builds the struct without `..Default::default()` (semver: a minor in 0.y).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
