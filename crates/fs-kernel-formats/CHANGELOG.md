# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## Unreleased

- Changed (AI-written, Claude Sonnet 5.5, c16; the format split of the format page, DECISION-interfaces-three-waves section 3): the OBJECT part of the format graph LEAVES this crate for the new repo `fs-lib-formats` (it depends on this leaf, never the other way): `FormatGraph`, `Merge`, `Formats`, `Limits`, `Order`, `Assignments`, `Choice`, `AttachRefused`, `DirectorySource`, `Loaded`, `Merge::from_directory`, with their tests and compile_fail rows. STAYS here, in the new `family.rs`: `FamilyKey`, `NodeKey`, `Capability`, `FormatNode` (about 100 lines; `FormatSpec::families`, `under` and `to_node` name them, and the software offer of the catalogs embeds `FormatSpec`). The dependency on `fs-kernel-signing` and the feature `fake` are gone from this crate (they were only for the directory and `Merge::start`). Nothing outside this crate used the moved items (grep over the workspace). The earlier lines of this section that name the moved items are history: read them in `fs-lib-formats`.

- Changed (BREAKING, rides the next breaking release; move 8 row 14; AI-written, Claude Sonnet 5.5, c5): `MediaType` is deleted here; the one type is `fs_kernel_types::MediaType` (same `new`, `of_scheme`, `as_str`, `kind`, `subtype`, same derives and RFC 6838 checks; its text field is public, the old one was private). `Declared`, `FormatSpec`, `Candidate` and `Finding` now hold the fs-kernel-types type. Move: `use fs_kernel_formats::MediaType` becomes `use fs_kernel_types::MediaType`. No re-export, no adapter.

- Added (AI-written, Claude Sonnet 5.5, c16): the format graph, module `graph`: `FormatGraph` (read side; only writer `Merge`, no constructor/Default/Deref/From<Graph>/Deserialize, three compile_fail rows), `FamilyKey`, `NodeKey`, `FormatNode` (field `claims`: a claim, checked at use), `Capability` (Read, Write, Detect, Convert), `Order` and `Assignments` (data of the directory or the person, never of a declaration), `Choice` (None, One, Ambiguous), `Limits`, `AttachRefused`. Additive. `FormatSpec::sub_class_of` goes with the first consumer's move (card).
- Added (AI-written, Claude Sonnet 5.5, c16): `FormatSpec::families` (+ `under(family)`, `to_node(key)`): the families a format hangs under, and the declaration as a graph node (claims from `reads`/`writes`). Additive; a spec with no family is refused at attach (`NoFamily`).

- Added (AI-written, Claude Sonnet 5.5, c16): `DirectorySource` (a checked directory: proof `fs_kernel_signing::Verified`, families, formats, order), `Loaded`, `Merge::from_directory`; dependency on fs-kernel-signing. Changed (behaviour, unreleased only): `Merge::start` needs the feature `fake` (test-only; a release tree must not enable it).

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types (no API change).
