# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Changed (BREAKING; AI-written, Claude Sonnet 5.5, c4; cut CUT-sealed-caller-facts, Advisor1 + Advisor4): `module::Caller::Connection` holds the ONE measured type `fs_kernel_way::Caller` (a tuple variant) instead of the struct variant `{ system_id, system_name }`. The facts the system measured on a connection can no longer be made up by a crate: `fs_kernel_way::Caller::new` is not public, a test makes one with the feature `fake` of the way port (`Caller::made_up`). New dependency `fs-kernel-way` 0.15; the features `fake` and `conformance` switch its `fake` on (test equipment, never a release feature: `tests/caller_sealed.rs` reads the tree). No alias of the old variant.

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
- Added (additive; AI-written, Claude Sonnet 5.5, c6; C5 shape): the read word `ModuleRead::forms` (default: the empty list, so every module is unchanged) and its carrier `module::FormEntry` (name, version, `type_word`, fields as `FieldBasic` words, optional `FormMap` of `items`, `label`, `columns`), built only by `FormEntry::parse` from the edge struct `RawFormEntry`, with the checked words `FormWord` and `FieldBasic` and the refusal `FormEntryProblem`. A host hands the starter these entries for a sheet module that has no `catalog/forms.json`; `Declaration` is unchanged.
