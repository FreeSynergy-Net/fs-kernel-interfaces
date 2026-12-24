# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Changed (tightening of an error text, no signature change): `Digest::parse` repeats at most 80 bytes of a refused text in its message, escaped and cut at a character (it used to repeat the whole untrusted text); the cut of whitespace around the digits is now documented (tests in `tests/digest.rs`) (AI-written, Claude Sonnet 5.5)

- Added (tests only): the edges of `KeyRef::new`, `SignatureKind::new` and `Verified::by` with the kind `none` (`tests/values.rs`) (AI-written, Claude Sonnet 5.5)

## 0.9.0

- Changed (BREAKING, security path; AI-written, Claude Sonnet 5.5): `Verified` records the purpose that held. `Verified::by(verifier, purpose, digest, fingerprint)` takes the purpose of the request (one constructor, no second one without a purpose) and `Verified::purpose() -> &Purpose` reads it. A reader that acts on a proof compares it with its own purpose (`fs-kernel-formats`: `Merge::from_directory(.., expected)` refuses `WrongProof`). Conformance rule `verify: the proof carries the purpose of the request` and the mutant `ProofForOtherPurpose` (26 mutants). MIGRATION for every implementor of `Verifier`: pass `request.purpose` as the second argument of `Verified::by`. Callers found by grep over the checkouts: `fs-signing-openpgp` (src/detached.rs), `fs-lib-package-command` (src/fake/shelf.rs), `fs-module-packages` (crates/fs-package/tests/flow/fakes.rs, crates/fs-package-service/tests/door/world.rs). The release number goes to the release commit.

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
