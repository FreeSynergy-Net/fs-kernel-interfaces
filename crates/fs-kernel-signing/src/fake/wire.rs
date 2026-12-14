//! The text of the fake's detached signature.
//!
//! Pattern: Value object (parse, don't validate: anything that is not exactly this shape is `None`). Shaped like an
//! OpenPGP signature: a part the signature COVERS (`hashed:` purposes, in the MAC input) and a part anyone can change
//! without breaking it (`unhashed:` purposes, never in the MAC).

use crate::{CheckedName, Digest, Fingerprint, Purpose};

/// What a signature file says: which key, until when, the purposes inside and outside the signed part, the keyed hash.
pub(crate) struct Wire {
    pub fingerprint: Fingerprint,
    pub until: Option<u64>,
    pub hashed: Vec<Purpose>,
    pub unhashed: Vec<Purpose>,
    pub mac: String,
}

fn hex(key: &str, what: &str) -> Fingerprint {
    Fingerprint::parse(Digest::of(format!("{what}-of-{key}").as_bytes()).as_str())
        .expect("a sha256 is 64 hex digits")
}

/// The fingerprint of the PRIMARY key of the key named `key`.
#[must_use]
pub fn primary_of(key: &str) -> Fingerprint {
    hex(key, "primary")
}

/// The fingerprint of the signing SUBKEY of `key`: the one a signature names, as a real OpenPGP signature does.
#[must_use]
pub fn subkey_of(key: &str) -> Fingerprint {
    hex(key, "subkey")
}

fn list(purposes: &[Purpose]) -> String {
    let names: Vec<&str> = purposes.iter().map(CheckedName::as_str).collect();
    names.join(",")
}

/// The keyed hash over the artifact hash, the end and the hashed purposes (a toy MAC; the "secret" is derived from
/// the key name).
pub(crate) fn mac(key: &str, digest: &Digest, until: Option<u64>, hashed: &[Purpose]) -> String {
    let until = until.map_or_else(|| "-".to_owned(), |u| u.to_string());
    Digest::of(format!("secret-of-{key}|{digest}|{until}|{}", list(hashed)).as_bytes()).to_string()
}

pub(crate) fn write(wire: &Wire) -> Vec<u8> {
    let until = wire.until.map_or_else(|| "-".to_owned(), |u| u.to_string());
    format!(
        "{}\n{until}\nhashed:{}\nunhashed:{}\n{}\n",
        wire.fingerprint,
        list(&wire.hashed),
        list(&wire.unhashed),
        wire.mac
    )
    .into_bytes()
}

fn purposes(line: &str, tag: &str) -> Option<Vec<Purpose>> {
    let rest = line.strip_prefix(tag)?;
    if rest.is_empty() {
        return Some(Vec::new());
    }
    rest.split(',').map(|p| Purpose::parse(p).ok()).collect()
}

pub(crate) fn read(bytes: &[u8]) -> Option<Wire> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut lines = text.strip_suffix('\n')?.split('\n');
    let (fingerprint, until) = (lines.next()?, lines.next()?);
    let (hashed, unhashed, mac) = (lines.next()?, lines.next()?, lines.next()?);
    if lines.next().is_some() || Digest::parse(mac).is_err() {
        return None;
    }
    let until = match until {
        "-" => None,
        n => Some(n.parse().ok()?),
    };
    Some(Wire {
        fingerprint: Fingerprint::parse(fingerprint).ok()?,
        until,
        hashed: purposes(hashed, "hashed:")?,
        unhashed: purposes(unhashed, "unhashed:")?,
        mac: mac.to_owned(),
    })
}

/// The same signature with its hashed purposes replaced and everything else kept: the MAC is NOT made again.
pub(crate) fn with_hashed(bytes: &[u8], hashed: Vec<Purpose>) -> Option<Vec<u8>> {
    read(bytes).map(|wire| write(&Wire { hashed, ..wire }))
}

/// The same signature with its unhashed purposes replaced: anyone can do this to a real signature too.
pub(crate) fn with_unhashed(bytes: &[u8], unhashed: Vec<Purpose>) -> Option<Vec<u8>> {
    read(bytes).map(|wire| write(&Wire { unhashed, ..wire }))
}
