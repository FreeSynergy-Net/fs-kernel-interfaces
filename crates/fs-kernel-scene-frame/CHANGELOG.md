# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.9.1

- Changed (AI-written, Claude Sonnet 5.5): the minimum of `fs-kernel-registry` is 0.8.7. No API change.

## 0.9.0

- Removed in 0.9.0 (breaking, deletion release; AI-written, Claude Sonnet 5.5, c12 for c6): `NullBytes::standing_in_for(&str)` (the old shape; use `NullBytes::standing_in(TransportId)`). Measured on 23.12.2026: no caller in the workspace (only its own definition) and none in the org checkouts or C8's scene-bytes branch.
