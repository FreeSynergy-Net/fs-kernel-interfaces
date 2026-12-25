# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.11.0

- Changed (release only, no code change; AI-written, Claude Sonnet 5.5): the public API names types of fs-kernel-interfaces 0.12.0 (or of a crate that does), so the version moves a minor.

## 0.10.0

- Changed (breaking, public dependency; AI-written, Claude Sonnet 5.5): its public API names `fs_kernel_person_directory::FakeDirectory` (0.10.0), so the type identity changes with it. No API change of its own.

## 0.9.0

- Changed (breaking, public dependency W2; AI-written, Claude Sonnet 5.5, c6): its public API names fs_kernel_person_directory::FakeDirectory (Sample::directory), and that crate is now 0.9.0, so the type identity of that item moves with it (no change of its own code).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-jscalendar 0.2.1 (on fs-kernel-types), which drops the last retired package fs-types from the lock (no API change).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
