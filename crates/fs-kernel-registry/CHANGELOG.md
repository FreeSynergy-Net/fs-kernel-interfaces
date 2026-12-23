# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Added `Graph<S>`, `Bounds`, `GraphRefused` (module `graph`): the ONE generic kind graph (several parents, no cycles, bounds as data, pure queries `parents`, `ancestors`, `descendants`, `is_under`). Additive. The leaf holds the TYPE only: every owner (formats, OS families, object kinds) wraps it in its own type whose only constructor is the owner's writer (no `Deref`, `Default`, `From<Graph>`, `serde::Deserialize` or writable accessor on that wrapper) and defines its own marker; a query API takes the wrapper, never a bare `Graph<S>`.
