# GeneratorName gate (0.7.0), repo fs-kernel-interfaces, branch unreviewed/generator-name
Workflow module-check, step build. Level 2.

Head: see `git log -1` (pushed, verified with ls-remote on the GitHub URL).
2 commits on 45005c2c: c747c8d (the work), then a follow-up for the 300-line limit of fake/sample.rs (first commit had 301; fixed in the second, no force push).

## What
- New `crates/fs-storage/src/generator_name.rs`: `GeneratorName`, a `fs_types::contract_name::CheckedName` (parse -> `TypeProblem`), `new`, `FromStr`, `TryFrom<&str>`, `Display`. Form = provider-key form: 1..128 bytes ASCII letters, digits, `-_.`, first a letter (refuses empty, separators, control chars, bidi, blanks, over-long). Held in fs-storage, no fs-types release.
- `StorageProvider::scope(&GeneratorName, ..)`, `WriteOpts.generator` and `Entry.generator`: `Option<GeneratorName>`. Fake (scope_of, write, sample), kit, tests adapted. Exported from lib.rs.
- Kit: new rule `scope.generator.name` (src/conformance/generator.rs, public `conformance::generator_rule(parser)`), registered in run.rs and in `COVERED_BY_RULES` (Scope). Mutants: broken parsers in tests/generator_name.rs (accept all, accept empty, accept separator, accept control chars, no length limit, refuse all), all caught. No `Fault` mutant because the check lives in the type (a bad generator cannot reach a provider). The old rule "unknown generator gives nothing" stays.
- CHANGELOG 0.7.0 breaking entry with migration; CHECKLIST gate line ticked (14.12.). No version bump, no tag.

## Gates
fmt ok; clippy workspace pedantic -D warnings: clean (one first failure, clippy::type_complexity in my test, fixed with a type alias); check_rust_rules: 0 errors after the fix (first run 1 error: sample.rs 301 > 300, fixed); cargo test -p fs-storage --all-features --locked: all 7 result lines ok. Only fs-storage changed (no other workspace crate uses these types).

## Consumers in other repos
grep over /srv/FreeSynergy/fs-module-* and fs-lib-*: no use of fs-storage types or of generator with scope/WriteOpts (no hits). Matches the checklist note that no implementor exists outside the interfaces repos.

## Not covered / questions for advisors
- Form choice: same form as ProviderName (own 10-line rule, not delegated, so a generator is not coupled to "provider"). Should it delegate to ProviderName::parse or allow a narrower/wider form (e.g. lowercase only)?
- Error type is TypeProblem (CheckedName), not storage Error; an adapter at the wire edge maps it.
- A kind that is a `Fault` mutant for the rule was not built (see above).
