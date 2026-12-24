# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Added (additive, AI-written, Claude Sonnet 5.5, c6; operator paper `PAPER-operators-a3-2026-12-24`, security class): the module `door` (use `fs_kernel_guard::door::Refused`; the name `Refused` of the root is taken by the old AI-release types, which move out to `fs-operators-guard-actors` later, then `door` is flattened). `Guard`: its OWN sealed type over the closed `GuardTree` (`And`, `Or`, `AtLeast { k, of }`, `Leaf(PositiveRef)`; NO NOT, XOR, NAND, NOR, implication or deny-list), made only by `Guard::new` / `bounded` / `from_stored` (the one validator: empty lists, k = 0, k > n, empty allow-list, depth and node bounds `GuardBounds`, a branch without a positive base; a stored NOT is refused whole at load). Three values (`Answer`), refuse wins. `Target`, `OperatorRef`, `RefusalCode` (closed), `Refused { by, code }`. `GuardRegistry` (+ `GuardRegistryAsync`, `ReadyRegistry`), `HighWaterMark` (vanished guards), `ActorsFloor` (handed to `Evaluator::new`, so a step without a floor cannot be built), `Evaluator::evaluate` (one revision per step, all levels AND-ed, fail closed) and `Passed` (sealed constructor, not Clone, taken by value, `check` refuses another target, actor or a moved revision). Kit (feature `conformance`): `run_door_conformance` with 13 numbered rows and the fakes `FakeRegistry`, `FakeFacts`, `FakeFloor`. Fix round (pair 2 musts): the mark kept OUTSIDE the store is `HighWaterMark { revision, count, digest }`, written ONLY by the human-only command together with its change; the evaluator passes only when the registry's (revision, count, digest) EQUALS it (a rollback, a silent delete, a swap at the same count and a revision raised without the command all refuse as `Vanished`); no loader adopts a mark from the store (`raised` and `read_from` are gone). `GuardRegistry::digest` and `guard_set_digest` (canonical form, SHA-256 of fs-kernel-signing, new dependency with feature `measure`). Named limit: store and mark rewritten together look like a first start until the vault anchor. `Target::object` takes an `ObjectId` (two objects with the same marks are two targets; a `Passed` for one is refused for the other). The stored tree is bounded while it is converted (node count), `GuardBounds` has `max_listed` (default 64, `with_max_listed`, `GuardProblem::ListTooLong`), and a `GuardBody::Tree` from a registry is re-checked against the evaluator's bounds (`Guard::fits`). `Refused::differed()` (`Differed`: revision, count or digest) says which part of the mark differed (the code stays `Vanished`). `GuardRegistry::digest` is computed from the bound rows at every read, never stored or cached. Release: the next minor, by the release commit.

## 0.10.0

- Changed (breaking, public dependency; AI-written, Claude Sonnet 5.5): its public API names `ProgramName` of fs-kernel-interfaces 0.10.0, so the type identity changes with it. No API change of its own.

## 0.9.0

- Changed (breaking, public dependency W2; AI-written, Claude Sonnet 5.5, c6): its public API names ProgramName of fs-kernel-interfaces 0.9.0, so the type identity of that item moves with it (no change of its own code).
- Added (AI-written, Claude Sonnet 5.5, c4): `GuardMethod`, the nine words of the guard's signed protocol (`ALL`, `as_str` = the exact word in the signed bytes, `parse`, `served_word` -> `Option<ServedWord>`), with `ServedWord` and `UnknownMethod`. Additive; fs-guard and the read crate of the guard module switch to it (the old `fs_guard::Method` is deleted there, no alias).
- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-interfaces 0.9.0 (no API change of its own).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
