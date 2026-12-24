# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.10.0

- Changed (breaking, public dependency; AI-written, Claude Sonnet 5.5): its public API names `ProgramName` of fs-kernel-interfaces 0.10.0, so the type identity changes with it. No API change of its own.

## 0.9.0

- Changed (breaking, public dependency W2; AI-written, Claude Sonnet 5.5, c6): its public API names ProgramName of fs-kernel-interfaces 0.9.0, so the type identity of that item moves with it (no change of its own code).
- Added (AI-written, Claude Sonnet 5.5, c4): `GuardMethod`, the nine words of the guard's signed protocol (`ALL`, `as_str` = the exact word in the signed bytes, `parse`, `served_word` -> `Option<ServedWord>`), with `ServedWord` and `UnknownMethod`. Additive; fs-guard and the read crate of the guard module switch to it (the old `fs_guard::Method` is deleted there, no alias).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-interfaces 0.9.0 (no API change of its own).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
