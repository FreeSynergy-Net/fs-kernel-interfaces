# fs-kernel-connection

The connection standard of FreeSynergy, first step: the rule every outside address must pass, and the one capability `Fetch` that brings public internet bytes in.

Parts written with AI assistance (Claude). Working version, only lightly tested, may change.

## What it is

- `AddressRule`: which address a fetch may go to. Moved here from the calendar feed code of `fs-kernel-events` (which now calls it). For a public source: https only, no user name, no port, only the hosts of the entry's `HostList` (plain names: no wildcard, no IP address, no port), and EVERY address the host resolved to must be public (one private, loopback or link-local address refuses the host). The address is parsed once with the WHATWG parser (`url` crate) and the checked value carries the parsed `Url`, so a client never re-reads text; a source address with a backslash, a non-ASCII host or a trailing dot is refused. A fetch never connects without a checked address: an empty resolution is refused under every rule. It is a pure check: the resolver's answer is passed in, so the crate has no sockets and compiles for WASM. A refusal is a word (`AddressRefusal`), never the address.
- `Fetch`: the trait. `fetch(entry, params, ctl)` gives `Fetched` (bounded bytes, media type, `Expires` and `ETag`, the name of the attribution, and where it was served from, with its age when not fresh) or a `FetchRefusal` (off-list, redirect, private, not-https, too-big, too-slow, not-yet-expired, offline, limited, no-credential-allowed, unknown).
- What crosses it: `SourceRef` (the name of an entry), `SourceParams` (typed, coarsened members only: a cell, a tile, a date window), `Ctl` (now, caps, limiter hint; time arrives only through it), `SourceSheet` (hosts and limits as data; the floors are in code).

## Features

- `kit`: the conformance kit (`kit::FetchSuite`, rows K1 to K24). Every implementation of `Fetch` runs it with a `kit::Fixture`.
- `fake`: `fake::FakeFetch`, answers from recorded entries (redirects, resolved addresses, bodies; `data/sample.toml`, invented hosts), no network. It passes its own kit.

## What is deliberately not here

The HTTP implementation, the egress layer, the limiter, accounts, abilities and the entry records (later steps of the connection contract).

## Licence

MIT OR Apache-2.0.
