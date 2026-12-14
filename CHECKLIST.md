# Open work – fs-kernel-interfaces

These are the open items for this repo, moved here from the program checklist.

- [ ] Contract 0.7.0: the calling program goes into the stamp, if the check finds it missing.
- [ ] A module setting must be storable per program or for all; check the calling program in the stamp, deferred to 0.7.0.
- [ ] Store.programRules (read only) is in schema/settings.capnp on main; left: confirm it is in a tagged interfaces release, then drop this line.
- [ ] K1S-C1 (signing/catalogs review, before V1): proofs can be minted by any code: Verified::by / Vouched::by are pub; add a fs-tool-release gate check (allowed only inside verifier/trust impls, old-stock list), fix the misleading conformance doc line.
- [ ] K1S-C2 (signing/catalogs review, before V1): Vouched::by accepts an empty, non-plain or `none` key; return Option<Vouched> and test it.
- [ ] K1S-C3 (signing/catalogs review, before V1): Vouched binds no SourceId/FileName; carry both and add Vouched::demanded_by(&SourceDemand).
- [ ] K1S-C4 (signing/catalogs review, before V1): claims are not bound to the bytes; Exchange::read refuses when claims serial differs from the seen serial, plus a conformance row.
- [ ] K1S-C5 (signing/catalogs review, before V1): Verified records no key role (KeyRef); carry the role, installer demands `release`, conformance row for a key of another role.
- [ ] K1S-C6 (signing/catalogs review, before V1): serial lock-out with a stolen key (serial = u64::MAX); document the recovery path or bound the serial jump by a profile value.
- [ ] K1S-C7 (signing/catalogs review, before V1): split view between clients is not detectable; threat-model document card, later a witness/transparency module.
- [ ] K1S-C8 (signing/catalogs review, before V1): Version::parse is not canonical (`1.+2.3`, `01.2.3`); refuse leading `+` and zeros, round-trip through Display, add tests.
- [ ] K1S-C9 (signing/catalogs review, before V1): PackageName and Release allow upper case, trailing `.` and Windows device names; reuse the FileName rule object or drop the file-name claim.
- [ ] K1S-C10 (signing/catalogs review, before V1): release order is trusted from the wire; Offer::newest/for_target must rank by the named VersionOrder (or newest_by).
- [ ] K1S-C11 (signing/catalogs review, before V1): Digest::parse echoes unbounded untrusted input and trims; echo at most 80 bytes escaped, refuse or document the trim.
- [ ] K1S-C12 (signing/catalogs review, before V1): Page.limit is an unbounded usize; add a PageSize value object with a ceiling from data.
- [ ] K1S-C13 (signing/catalogs review, before V1): primitives in public signatures (SourceId, EntryId, DestinationId, WorkId, urls, bare u64 times, &str kinds/fingerprints); typed Timestamp/Serial/Url/Fingerprint, security-relevant first, one card per crate on the 0.7.0 branch.
- [ ] K1S-C14 (signing/catalogs review, before V1): VerifyRequest.now = None silently uses the system clock; make now required.
- [ ] K1S-C15 (signing/catalogs review, before V1): missing tests: Verified::by refuses `none`, Digest::parse refusals, KeyRef/SignatureKind::new edges, Version::parse/Release::new edges; schedule cargo mutants -p fs-kernel-signing -p fs-kernel-catalogs before V1.
- [ ] SECURITY C-1 (person review): the person.facts caller rule needs a module-seat identity in the contract and fs-rpc (only the group service's module seat may call it); owners C3/C1, built in the 0.7.0 shape. HARD GATE: no value for supervised before the seat rule is in force; supervised_is_always_unknown stays.
- [ ] C-2 (person review): the person.facts answer becomes a typed contract value with one parser, shared by person and the group adapter (0.7.0 contract round).
- [ ] N1: the capabilities.txt description of actor.kind.change says "a change between fixed abilities is refused"; the agreed rule is: human to ai allowed (correction toward the safe side), ai to human refused, not on the own record, first assignment from absent allowed; fix the text at the next capability touch.
- [ ] 0.7.0 K1: an empty RevisionToken must be impossible (from_wire(String::new()) still builds Some(empty)); add a kit test.
- [ ] 0.7.0 K2: the fs-kernel-rpc reader on next uses only from_wire_text.
- [ ] 0.7.0 N1: release note for the Invocation.expect and Param.carried breaks.
- [ ] fs-storage tests copy_depth and matrix_meta do not compile under `cargo test --all-targets` without --all-features (same on main); fix the feature gating.
- [ ] C-LC1 (license, trait review part A): the spelling `license` is decided for crate and types; check that docs, the checklist and the catalog texts of the other repos use it too (prose may say "licence").
- [x] C-LC2 (license, trait review part A): `Provenance` and `PersonProfileRef` come from `fs-types` once it is released; replace `crates/fs-kernel-license/src/stand_in.rs` by `pub use fs_types::{Origin, PersonProfileRef, Provenance};` and raise the `fs-types` requirement of the crate. Done 14.12.2026 (fs-types 0.1.10, stand_in.rs removed).
- [ ] C-LC3 (license, trait review part A): re-check `typesec-odrl` at each LC step (it may grow the license vocabulary); if so, swap behind the `Constraint` / `Policy` traits.
- [ ] LC-1 follow-up: `Term` is checked for its form only; membership in the ODRL 2.2 common vocabulary is data of the table (LC-2) and a check of the loader.
- [ ] LC-1 follow-up: the kit rows ask the actions `reproduce`, `distribute`, `derive`, `commercialize`; add `shareAlike`-bearing actions and a constraint row (`Until`, `Purpose` compared against each other) once LC-2 brings real rows.
- [ ] P5-5 (not-set-up-yet, frontends): frontends read `Page.notice` (`not-set-up-yet`, text `common.not-set-up-yet`) and open the form `me` (forms/starter); change in the frontend repos, not here.
- [ ] fs-kernel-license is `publish = false` until `fs-types` 0.1.10 is served and `stand_in.rs` is replaced (review MUST 4); then set `publish = ["freesynergy"]` again (see C-LC2).
