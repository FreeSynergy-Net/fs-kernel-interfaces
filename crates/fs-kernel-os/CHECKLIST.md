
## fs-kernel-os proof rows on Windows (c8, 24.12.2026; Windows run 51483794464; rule of the user: paths belong to the OS object)
- [x] The rows of `tests/prove.rs` take their anchors and paths from the fixture places of the kit (`FakePlaces::system_root`, `home_root`, `tools_root`, `other_root`, `outside_path`, `climbing_path`, `tool_path`; valid absolute paths on unix and on Windows), so the same rows run on both. `common/lying.rs` names the kit's temporary root, not `/tmp`.
- [x] `cfg` only where the tested code is OS-bound: the device and run places row is `cfg(unix)`; the rows over the real `/usr/bin` and the launcher floor (`tests/prove_tools.rs`, the real-tool row) are `cfg(any(linux, android))`, the systems whose floor and real tools they read.
- [ ] The Windows counterpart of the fixture places and of the real-tool rows lives in `fs-os-windows` (its places and floor, drive-letter paths, owner and ACL facts) when its reader of file facts exists (card N2).
- [ ] A row that fails when a test of this crate names an OS path literal (`"/usr`, `"/tmp`, `"/home`, `"/opt`) outside the files that are gated for those systems.

## The part `screen` (25.12.2026; AI-written, Claude Sonnet 5.5)
- [x] Listing part: `ScreenSource` (screens, windows), `OsFamily::screen`, `FakeScreen`, row K20 (local head, additive, not released).
- [ ] Pixel part (security class, own review): a picture value, `grab_screen` that needs a permit only the person's whole-screen consent can make (asked every time, never remembered), `grab_window` (a minimized window has none), a row that no way builds the permit alone. Waits for the consent types of the guards wave.
- [ ] Add `screen` to the golden security table of K2 (which family answers it) when the pixel part exists.
- [ ] The Linux source is the feature `screen` of `fs-os-linux`; the Windows source is a card in `fs-os-windows`.
