//! The text of the fake's detached signature.
//!
//! Pattern: Value object (parse, don't validate: anything that is not exactly this shape is `None`).

use crate::Digest;

/// What a signature file says: which key, until when, and the keyed hash.
pub(crate) struct Wire {
    pub fingerprint: String,
    pub until: Option<u64>,
    pub mac: String,
}

pub(crate) fn fingerprint_of(key: &str) -> String {
    format!("fp-{key}")
}

/// The keyed hash of the artifact hash (a toy MAC; the "secret" is derived from the key name).
pub(crate) fn mac(key: &str, digest: &Digest, until: Option<u64>) -> String {
    let until = until.map_or_else(|| "-".to_owned(), |u| u.to_string());
    Digest::of(format!("secret-of-{key}|{digest}|{until}").as_bytes()).to_string()
}

pub(crate) fn write(wire: &Wire) -> Vec<u8> {
    let until = wire.until.map_or_else(|| "-".to_owned(), |u| u.to_string());
    format!("{}\n{until}\n{}\n", wire.fingerprint, wire.mac).into_bytes()
}

pub(crate) fn read(bytes: &[u8]) -> Option<Wire> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut lines = text.strip_suffix('\n')?.split('\n');
    let (fingerprint, until, mac) = (lines.next()?, lines.next()?, lines.next()?);
    if lines.next().is_some() || fingerprint.is_empty() || Digest::parse(mac).is_err() {
        return None;
    }
    let until = match until {
        "-" => None,
        n => Some(n.parse().ok()?),
    };
    Some(Wire {
        fingerprint: fingerprint.to_owned(),
        until,
        mac: mac.to_owned(),
    })
}
