# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.9.0

- Changed (breaking, public dependency W2; AI-written, Claude Sonnet 5.5, c6): its public API names BlobDecl, CommandKey and Value of fs-kernel-interfaces 0.9.0, so the type identity of that item moves with it (no change of its own code).
- Changed (tests only; AI-written, Claude Sonnet 5.5, c4): the tests make their caller with `fs_kernel_way::Caller::made_up` (the old struct variant of `Caller::Connection` is gone, see fs-kernel-interfaces).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-interfaces 0.9.0 and fs-kernel-catalogs 0.9.0 (no API change of its own).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-jscalendar 0.2.1 (on fs-kernel-types), which drops the last retired package fs-types from the lock (no API change).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
