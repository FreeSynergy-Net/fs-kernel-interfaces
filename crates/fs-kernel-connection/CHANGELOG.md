# Changelog

Baseline: the lockstep release 0.8.6 (see the root CHANGELOG.md, frozen at 0.8.6; from the next release this crate's own version and this file are the record).

## 0.8.8

- Changed (AI-written, Claude Sonnet 5.5): the minimum of `fs-kernel-types` is 0.2.6 (raised for the whole workspace). No API change.

## 0.8.7

- Changed (AI-written, Claude Sonnet 5.5, c6): depends on fs-kernel-types instead of the retired package fs-types and fs-kernel-types-conformance instead of the retired fs-conformance (no API change).

## 0.8.6

### Added

- New crate, additive beside the existing contract crates (written with AI help, Claude Sonnet 5.5, worker): the trait `Fetch`, the rule `AddressRule` (https only, host allow-list `HostList`, every resolved address checked), the value objects `SourceRef`, `SourceParams` (members `CellParam`, `TileParam`, `DateWindow`), `Ctl`, `Fetched`, `CacheFacts`, `Served`, `SourceSheet`, `AttributionRef`, the typed refusals `FetchRefusal` and `AddressRefusal`, the conformance kit (feature `kit`, rows K1 to K14) and a recorded fake (feature `fake`). Working version, only lightly tested, may change.

### Changed

- `AddressRule` moved here from `fs-kernel-events` (`ssrf.rs`); `fs_kernel_events::ssrf::refusal` keeps its signature and its codes (`url.scheme`, `url.host`, `url.credentials`, `url.private`) and calls the moved rule.

### Fix round 1

- `AddressRule` parses once with the `url` crate and `CheckedUrl` carries the `Url`; source addresses with a backslash, non-ASCII host or trailing dot are refused. An empty resolution is refused under every rule (`AddressRefusal::Unresolved`, `FetchRefusal::Unresolved`). `is_global` also refuses `100::/64` and `fec0::/10`. Kit rows K15 to K19.
- Added: `ByteRange` and the parameter member `ParamMember::Range` (becomes the HTTP `Range`; the size cap applies to the range length), the refusals `RangeNotSatisfiable` and `BadRange`, kit rows K20 to K24 (range honoured, capped, whole body refused, outside the file, wrong length or `Content-Range`).
