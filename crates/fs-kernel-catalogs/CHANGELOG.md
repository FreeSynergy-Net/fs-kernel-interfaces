# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Added (additive; conformance kit, feature `conformance`): `conformance::run_trust(&dyn SourceTrust, &TrustFixture)`, run by every trust object: it vouches for the good file at first contact, and a memory that cannot be read (`Memory::Unreadable`) is refused with `TrustRefusal::Failed` (AI-written, Claude Sonnet 5.5)

- Added (tests only): the edges of `Release::new` and `Release::strict` (`tests/release.rs`) (AI-written, Claude Sonnet 5.5)

- Changed (behaviour through fs-kernel-os; AI-written, Claude Sonnet 5.5): `Release::strict` answers `None` for a foreign version with a sign or a leading zero (`1.02.3`, `1.+2.3`, AppStream versions of foreign software), because `fs_kernel_os::Version::parse` is now canonical. `Release::new` still keeps the text as written; callers that need an order for such a version use the named `VersionOrder`, not `strict()`.

## 0.10.0

- Changed (BREAKING; AI-written, Claude Sonnet 5.5): `software::{PackageName, Version, Stage, Pre}` are deleted here; the one types live in `fs_kernel_os` (byte-identical code). Public fields and functions (`Declaration.package`, `Offer.name`, `Requirement.name`, `Offered::package`, `OpenAnswer.package`, `run_offer_link`, `Release::strict`, `From<Version> for Release`) now name the `fs_kernel_os` types. Move: `use fs_kernel_catalogs::software::PackageName` becomes `use fs_kernel_os::PackageName` (likewise `Version`, `Stage`, `Pre`); add the dependency `fs-kernel-os`. No re-export, no adapter.

## 0.9.0

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-interfaces 0.9.0 (optional `link` feature; no API change of its own besides the removals below).
- Removed in 0.9.0 (breaking, deletion release; AI-written, Claude Sonnet 5.5, c12 for c6; family 2; fs-kernel-catalogs 0.9.0): the three overdue deprecated adapters of 0.7.2: `ThemeKind::key` and `ThemeKind::from_key` (use `word` / `from_word`) and `Origin::key` (use `word`; C8's report names it `ThemeRef::key`, the item sits in `impl Origin`). The `Keyed::key` trait method of `ThemeKind` is unchanged. Measured on 22.12.2026 over the origin default branch of all 192 org repos: no code uses them (only a doc comment in fs-kernel-components `theme_registry.rs:7`); inventory `ideas/INVENTORY-interfaces-0.9.0-deletions-2026-12-22.md` section 8.

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
