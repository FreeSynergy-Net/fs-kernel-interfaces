# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Changed (tests only): `copy_depth`, `matrix_meta`, `generator_name` and `blob_lifecycle` need the feature `fake` (`required-features`), so `cargo test --all-targets` compiles without `--all-features` (AI-written, Claude Sonnet 5.5)

## 0.9.1

- Changed (AI-written, Claude Sonnet 5.5): the minimum of `fs-kernel-types` is 0.2.6 (raised for the whole workspace). No API change.

## 0.9.0

- Added (AI-written, Claude Sonnet 5.5, c6; paper files.content.get/set): `StorageProvider::replace(id, expect, src, ctl)`: replace the content of a file by its id if its revision (`Entry::etag`, an opaque provider string typed `Revision` that changes with every content change) is still `expect`. A new trait method with a default (`Unsupported`, `storage.replace`): fails closed. New capability bit `StorageCaps::replace`. ADR 0070 addendum 2026-12-23: this is an edit by id, not a name conflict.
- Added: typed refusal `Error::RevisionConflict { current }` (problem `storage/revision-conflict`, status 409); `Error` is `non_exhaustive`.
- Added: conformance rows `replace.revision-race`, `replace.wrong-revision`, `replace.only-files` (run only for a provider whose caps offer `replace`; `caps.honest` also checks that one without the bit answers `Unsupported`); the fake implements `replace`, four new faults `ReplaceIgnoresRevision`, `ReplaceWrongCurrent`, `ReplaceWritesFirst`, `ReplaceAnyKind`. The fake's file revision is the sha256 hex of the content (its own choice; the contract says only opaque, changes with the content; the rows need only "changes when the bytes change" and "a stale revision is refused").
- Changed (BREAKING; AI-written, Claude Sonnet 5.5, c6): `Entry::etag` is `Option<Revision>` (was `Option<String>`), `replace(.., expect: &Revision, ..)` and `Error::RevisionConflict { current: Revision }`. New `Revision` (opaque, not empty, at most `MAX_REVISION_BYTES` = 256 bytes, only visible ASCII `0x21..=0x7E` without the double quote (RFC 9110 entity-tag characters; a provider adapter strips the quotes of a foreign etag first, reason `RevisionProblem::NotPrintable`); `Revision::new` / `TryFrom<&str>`, `Display`, `as_str`), new `RevisionProblem` and the refusal `Error::InvalidRevision { reason }` (problem `storage/invalid-revision`, 422). The revision is an opaque string of the provider that changes with every content change; only the local provider uses the sha256 of the content as lower-case hex, other providers use their own etags. `Error::Changed` is unchanged.
- Changed (BREAKING; AI-written, Claude Sonnet 5.5, c6): `StorageCaps` is `#[non_exhaustive]` and is built with `StorageCaps::none()` and the builders `with_create`, `with_write`, `with_rename`, `with_move_to`, `with_copy`, `with_trash`, `with_restore`, `with_range`, `with_watch`, `with_delta_since`, `with_scope`, `with_replace`; a later flag is then additive. Code that builds the struct by a literal must switch to the builders.

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
