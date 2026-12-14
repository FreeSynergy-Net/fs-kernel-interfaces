//! Pattern: Value Object (Newtype) – the fingerprint of a PRIMARY key in ONE canonical form, parsed once at the door.

/// The text is not a fingerprint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FingerprintError(pub String);

/// The fingerprint of a key or certificate as 40 or 64 lower-case hex digits (OpenPGP v4 and v6, a certificate
/// thumbprint). Canonical form: lower case, no spaces, no `0x`; `parse` folds the usual spellings (upper case,
/// groups of four) into it, so equality of two values is equality of two keys, never of two spellings.
///
/// In a proof ([`Verified`](crate::Verified)) and in [`PublicKey`](crate::PublicKey) it names the PRIMARY key of the
/// trusted certificate; a signature made by a subkey is mapped to its primary by the verifier. A key id of 16 digits
/// is not a fingerprint and is refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fingerprint(String);

impl Fingerprint {
    /// Takes 40 or 64 hex digits; spaces, upper case and a leading `0x` are folded away.
    ///
    /// # Errors
    /// [`FingerprintError`] when the text has another length or another character.
    pub fn parse(text: &str) -> Result<Self, FingerprintError> {
        let text = text.trim();
        let text = text.strip_prefix("0x").unwrap_or(text);
        let hex: String = text.chars().filter(|c| *c != ' ').collect();
        if matches!(hex.len(), 40 | 64) && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            Ok(Self(hex.to_ascii_lowercase()))
        } else {
            Err(FingerprintError(format!(
                "not a fingerprint in hex: {text}"
            )))
        }
    }

    /// The canonical hex digits.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
