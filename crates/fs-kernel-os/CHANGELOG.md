# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.9.0

- Added (additive; AI-written, Claude Sonnet 5.5, c6; user MUST: the installer shows what the person waits for at the password dialog): `ElevationStage` (`Asking`, `Running`, `Ended(ElevationEnd)`), `ElevationEnd` (`Ran(Ended)`, `Cancelled` = only the person said no, `NotAsked` = no dialog could be shown, `Blocked` = refused for a reason that is not the person; none of the three is a failed run), both `non_exhaustive`, and the defaulted `Privilege::ask_observed(&self, run, &mut dyn FnMut(ElevationStage))` (default: `ask`, then `Running`, `Ended`; real implementations override it: `Asking` before the dialog, `Running` after the person agreed, `Ended` last, each once). `ask` is unchanged. Intended use, no text in this crate: the host maps `Asking` to the text name `installer-status-waiting-password`, `Running` to `installer-status-running`, `Ended(Cancelled)` to `installer-status-password-cancelled`; `NotAsked` and `Blocked` each get their own text name by the host (C3). The default `ask_observed` cannot see why `ask` failed, so on `Err` it reports `Ended(Blocked)`, never `Cancelled`. Kit row K12 `check_elevation_stages`; mutants `FakePrivilege::with_late_asking`, `with_cancel_as_failed`; `with_not_asked_as_cancelled`; `PrivilegeFixture::fail_next_run`, `unaskable_next`, `block_next` (required methods; only the fake implements the trait).

- Added (additive; AI-written, Claude Sonnet 5.5, c4; cut CUT-update-out-of-starter, Advisor1 + C3): `PackageWork` (`Idle`, `Busy`, `Unknown`; only `Idle` `settled`) and the defaulted `PackageSystem::at_work` (default `Unknown`: fail closed), so a host that waits for a package transaction asks the system and the os crates (rpm, deb, msi) implement it; kit row K11 `check_package_work` (a held lock reads busy, a free one idle, an unreadable one or a silent system unknown; mutant `FakePackageSystem::guessing_idle`).

- Changed (breaking, public dependency W2; AI-written, Claude Sonnet 5.5, c6): its public API names Unsupported, Refusal and PackageName of fs-kernel-interfaces 0.9.0, so the type identity of that item moves with it (no change of its own code).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-interfaces 0.9.0 and fs-kernel-catalogs 0.9.0 (no API change of its own).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
