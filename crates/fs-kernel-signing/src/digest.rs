//! Pattern: Value object (Newtype) – a SHA-256 as 64 lower-case hex digits, checked once at the door.

/// SHA-256 of a file, as 64 lower-case hex digits. An approval, a catalog entry and a signature are bound to this value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Digest(String);

/// The text is not a SHA-256 in hex.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigestError(pub String);

impl Digest {
    /// Takes 64 hex digits (upper case is folded to lower case).
    ///
    /// # Errors
    /// [`DigestError`] when the text has another length or another character.
    pub fn parse(hex: &str) -> Result<Self, DigestError> {
        let hex = hex.trim();
        if hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            Ok(Self(hex.to_ascii_lowercase()))
        } else {
            Err(DigestError(format!("not a sha256 in hex: {hex}")))
        }
    }

    /// The 64 hex digits.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Digest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
