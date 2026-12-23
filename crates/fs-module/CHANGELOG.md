# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.9.0

- Added (additive; AI-written, Claude Sonnet 5.5, c6; C8 card): `CatalogProblem::field()`, the first segment of the refused path, for a reader that sorts problems by the top-level field. Note for readers: `object` and `activity` are required per command (they were optional for the starter before); hand-made fixtures must carry them.

- Changed (breaking; AI-written, Claude Sonnet 5.5, c6): the ONE typed `catalog/commands.json`: `ModuleCatalog` with `ModuleCatalog::parse(text) -> Result<_, CatalogProblem>` and the writer `to_json`/`to_value`, so the writer (fs-blueprint) and every reader share one type. Strict at EVERY level (`deny`-style: an unknown key is `catalog-unknown-key` with its path, no `flatten`, no tolerant fallback); a required `catalog_version` (x.y.z, the SHAPE version, separate from the module's optional `version` and from `contract_version`; an unknown one is `catalog-version-unknown`, checked before anything else). Typed words instead of `String` (`CommandKey`, `KindName`, `KindKey`, `ModuleName`, `ContractName`, `PartName`, `CommandWord`, `TextName`, `ParamPath`, `ActivityWord` ...); `human_only`/`seat_only` are one `CallerLimit` (both set = `catalog-both-limits`; the wire keeps the two booleans); `sees` (typed: `SeesDecl` with its source words and stay keys) and `projections` (typed) are checked key by key, an unknown or misspelt key inside them is refused with its path; `help` is `{ text: <name>, topic? }`, the old inline `help.text` map is refused with `catalog-old-inline-help`; `call` is kept as text and never interpreted; `forms` are `FormRef` (`name@x.y.z`, a bad one is `catalog-bad-forms-ref`); a field's `basic` is `BasicType` of fs-kernel-types (the sheet word). `commands: []` is valid. `CatalogCommand::declared`, `CatalogKind::declared`, `ModuleCatalog::declared_commands` and `declared_kinds` give the values the host and the checks already read (`DeclaredCommand`, `DeclaredKind`).
- Changed (breaking; AI-written, Claude Sonnet 5.5, c6): `read_sheet` reads the commands and kinds of a sheet through the same typed readers; a sheet command with an inline `help` map is refused (`sheet-read`).
- Removed (breaking; AI-written, Claude Sonnet 5.5, c6): `read_commands`, `read_kinds`, `read_rights` and `CommandsJsonError` (no shim: callers switch to `ModuleCatalog::parse`, in the same wave as the regenerated module packages; regenerated packages reach the channel BEFORE the starter or host release that refuses the old shape).
- Changed (breaking, public dependency W2; AI-written, Claude Sonnet 5.5, c6): its public API names BlobDecl, CommandKey and Value of fs-kernel-interfaces 0.9.0, so the type identity of that item moves with it (no change of its own code).
- Changed (tests only; AI-written, Claude Sonnet 5.5, c4): the tests make their caller with `fs_kernel_way::Caller::made_up` (the old struct variant of `Caller::Connection` is gone, see fs-kernel-interfaces).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-interfaces 0.9.0 and fs-kernel-catalogs 0.9.0 (no API change of its own).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-jscalendar 0.2.1 (on fs-kernel-types), which drops the last retired package fs-types from the lock (no API change).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
