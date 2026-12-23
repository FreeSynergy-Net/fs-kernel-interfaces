# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.10.0

- Changed (breaking; AI-written, Claude Sonnet 5.5, c8; decision Q92, step K1; NOT released, local branch; fs-kernel-way and the repo fs-os stay untouched until the last consumer has switched): the crate is a LEAF. It no longer depends on `fs-kernel-interfaces` or `fs-kernel-catalogs` (`cargo tree` shows only `fs-kernel-registry`, `fs-kernel-trusted-path`, `fs-kernel-types` and std-level crates). The types it needed are its own now: `Host` and `HostFact` (the facts are name and text, no `module::Value`), `Presence` and `SystemVersion` (`Presence::from_text` instead of reading an `Applied`), `Unsupported` (no wire form here), `PackageName`, `Version`, `Stage`, `Pre` (copied; the copies in interfaces and catalogs are deleted when they depend on this crate, K2), and the typed refusal `OsRefusal` / `OsRefusalKind` (`Forbidden`), which replaces `module::Refusal` in every part trait; the module edge maps it.
- Added: the module `link`, the former port `fs-kernel-way` moved in (`Way`, `Listener`, `Link`, `WayAddress`, `NullWay`, `Instances`, `StopSignal`, `CompanionPart`, `Caller`, `CallerSource`, `own_caller` and the identity readers per target). The seal: the constructor and the setters of `Caller` are `pub(in crate::link)`; `tests/seal.rs` finds a `Caller` built nowhere outside `src/link/`, every constructor or setter no wider than `link`, and `made_up` only behind the feature `fake`. The `compile_fail` rows of the seal moved unchanged (with the new path). New feature `fake` (the tests of the link, `Caller::made_up`): never default, never in a release tree. wasm32 builds.

## 0.9.0

- Added (additive; AI-written, Claude Sonnet 5.5, c6; user MUST: the installer shows what the person waits for at the password dialog): `ElevationStage` (`Asking`, `Running`, `Ended(ElevationEnd)`), `ElevationEnd` (`Ran(Ended)`, `Cancelled` = only the person said no, `NotAsked` = no dialog could be shown, `Blocked` = refused for a reason that is not the person; none of the three is a failed run), both `non_exhaustive`, and the defaulted `Privilege::ask_observed(&self, run, &mut dyn FnMut(ElevationStage))` (default: `ask`, then `Running`, `Ended`; real implementations override it: `Asking` before the dialog, `Running` after the person agreed, `Ended` last, each once). `ask` is unchanged. Intended use, no text in this crate: the host maps `Asking` to the text name `installer-status-waiting-password`, `Running` to `installer-status-running`, `Ended(Cancelled)` to `installer-status-password-cancelled`; `NotAsked` and `Blocked` each get their own text name by the host (C3). The default `ask_observed` cannot see why `ask` failed, so on `Err` it reports `Ended(Blocked)`, never `Cancelled`. Kit row K12 `check_elevation_stages`; mutants `FakePrivilege::with_late_asking`, `with_cancel_as_failed`; `with_not_asked_as_cancelled`; `PrivilegeFixture::fail_next_run`, `unaskable_next`, `block_next` (required methods; only the fake implements the trait).

- Added (additive; AI-written, Claude Sonnet 5.5, c4; cut CUT-update-out-of-starter, Advisor1 + C3): `PackageWork` (`Idle`, `Busy`, `Unknown`; only `Idle` `settled`) and the defaulted `PackageSystem::at_work` (default `Unknown`: fail closed), so a host that waits for a package transaction asks the system and the os crates (rpm, deb, msi) implement it; kit row K11 `check_package_work` (a held lock reads busy, a free one idle, an unreadable one or a silent system unknown; mutant `FakePackageSystem::guessing_idle`).

- Changed (breaking, public dependency W2; AI-written, Claude Sonnet 5.5, c6): its public API names Unsupported, Refusal and PackageName of fs-kernel-interfaces 0.9.0, so the type identity of that item moves with it (no change of its own code).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-interfaces 0.9.0 and fs-kernel-catalogs 0.9.0 (no API change of its own).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
