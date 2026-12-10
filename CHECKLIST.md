# Open work – fs-kernel-interfaces

These are the open items for this repo, moved here from the program checklist.

- [ ] Contract 0.7.0: the calling program goes into the stamp, if the check finds it missing.
- [ ] A module setting must be storable per program or for all; check the calling program in the stamp, deferred to 0.7.0.
- [ ] Store.programRules (read only) is in schema/settings.capnp on main; left: confirm it is in a tagged interfaces release, then drop this line.
- [ ] fs-kernel-catalogs, review MUST M2, second half: a far-future expiry still freezes a file; needs the profile entry `catalog.max-age`, an `issued` field in `Claims`, and a code floor read from the profile store (stricter yes, weaker never).
- [ ] fs-kernel-catalogs, conformance kit: add a row "a trust object refuses `Memory::Unreadable`" (`TrustRefusal::Failed`), run by every implementor.
