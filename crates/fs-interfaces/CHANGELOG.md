# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
- Added (additive; AI-written, Claude Sonnet 5.5, c6; C5 shape): the read word `ModuleRead::forms` (default: the empty list, so every module is unchanged) and its carrier `module::FormEntry` (name, version, `type_word`, fields as `FieldBasic` words, optional `FormMap` of `items`, `label`, `columns`), built only by `FormEntry::parse` from the edge struct `RawFormEntry`, with the checked words `FormWord` and `FieldBasic` and the refusal `FormEntryProblem`. A host hands the starter these entries for a sheet module that has no `catalog/forms.json`; `Declaration` is unchanged.
