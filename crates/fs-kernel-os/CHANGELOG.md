# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.9.0

- Added (additive; AI-written, Claude Sonnet 5.5, c4; cut CUT-update-out-of-starter, Advisor1 + C3): `PackageWork` (`Idle`, `Busy`, `Unknown`; only `Idle` `settled`) and the defaulted `PackageSystem::at_work` (default `Unknown`: fail closed), so a host that waits for a package transaction asks the system and the os crates (rpm, deb, msi) implement it; kit row K11 `check_package_work` (a held lock reads busy, a free one idle, an unreadable one or a silent system unknown; mutant `FakePackageSystem::guessing_idle`).

- Changed (breaking, public dependency W2; AI-written, Claude Sonnet 5.5, c6): its public API names Unsupported, Refusal and PackageName of fs-kernel-interfaces 0.9.0, so the type identity of that item moves with it (no change of its own code).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-interfaces 0.9.0 and fs-kernel-catalogs 0.9.0 (no API change of its own).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
