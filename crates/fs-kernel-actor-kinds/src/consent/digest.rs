//! The one digest function that binds a word, its version and its exact arguments.
//!
//! Pattern: Value Object + Pure Function - one canonical form, written once, called by the door, the checker and the kit.

use fs_kernel_types::SecretId;
use fs_kernel_types::contract_name::{CheckedName, CommandKey};
use sha2::{Digest, Sha256};

/// The domain-separation prefix of the digest.
const DOMAIN: &[u8] = b"fs-consent-v1\0";
/// The type tag of an argument of a secret kind; only [`ArgPart::secret`] can write it.
const SECRET_TAG: &str = "secret";

/// Why a digest or an argument part was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DigestError {
    /// Two arguments carry the same name.
    DuplicateName,
    /// A plain argument used the reserved type tag `secret`.
    ReservedTag,
    /// A text is longer than the length prefix (4 bytes) can hold.
    TooLong,
}

impl std::fmt::Display for DigestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::DuplicateName => "consent-digest-duplicate-name",
            Self::ReservedTag => "consent-digest-reserved-tag",
            Self::TooLong => "consent-digest-too-long",
        })
    }
}

impl std::error::Error for DigestError {}

/// Pattern: Value Object - one resolved argument as the confirm text shows it: name, type tag, canonical text. A secret is
/// held by its vault reference and never by its value.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ArgPart<'a> {
    name: &'a str,
    type_tag: &'a str,
    canonical: &'a str,
    secret: Option<SecretId>,
}

impl<'a> ArgPart<'a> {
    /// A plain argument: its name, the type tag (`string`, `int`, ...) and the canonical text of its value.
    ///
    /// # Errors
    /// `ReservedTag` for the type tag `secret`: a secret is built with [`Self::secret`].
    pub fn new(name: &'a str, type_tag: &'a str, canonical: &'a str) -> Result<Self, DigestError> {
        if type_tag == SECRET_TAG {
            return Err(DigestError::ReservedTag);
        }
        Ok(Self {
            name,
            type_tag,
            canonical,
            secret: None,
        })
    }

    /// An argument of a secret kind, bound by the canonical text of its vault reference, never by its value.
    #[must_use]
    pub fn secret(name: &'a str, reference: &SecretId) -> Self {
        Self {
            name,
            type_tag: SECRET_TAG,
            canonical: "",
            secret: Some(*reference),
        }
    }
}

impl std::fmt::Debug for ArgPart<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The value is never printed.
        write!(f, "ArgPart({}: {})", self.name, self.type_tag)
    }
}

/// Pattern: Value Object - the SHA-256 of a word, its version and its arguments. No public byte constructor: only
/// [`ArgsDigest::of`] makes one. Compared in constant time; printed as a short prefix only.
#[derive(Clone, Copy)]
pub struct ArgsDigest([u8; 32]);

impl ArgsDigest {
    /// The digest of `word@version` and `args`: the domain prefix, the length-prefixed (u32, big endian) `word@version`,
    /// then each argument sorted by name as length-prefixed name, type tag and canonical text.
    ///
    /// # Errors
    /// `DuplicateName` when two arguments share a name; `TooLong` when a text exceeds `u32::MAX` bytes.
    pub fn of(
        word: &CommandKey,
        version: &semver::Version,
        args: &[ArgPart<'_>],
    ) -> Result<Self, DigestError> {
        let mut sorted: Vec<&ArgPart<'_>> = args.iter().collect();
        sorted.sort_by(|a, b| a.name.cmp(b.name));
        if sorted.windows(2).any(|pair| pair[0].name == pair[1].name) {
            return Err(DigestError::DuplicateName);
        }
        let mut hasher = Sha256::new();
        hasher.update(DOMAIN);
        let head = format!("{}@{version}", word.as_str());
        prefixed(&mut hasher, &head)?;
        for part in sorted {
            prefixed(&mut hasher, part.name)?;
            prefixed(&mut hasher, part.type_tag)?;
            match part.secret {
                Some(reference) => prefixed(&mut hasher, &reference.to_string())?,
                None => prefixed(&mut hasher, part.canonical)?,
            }
        }
        Ok(Self(hasher.finalize().into()))
    }

    /// The first four bytes as hex, for the debug output only.
    fn prefix(&self) -> String {
        hex_prefix(&self.0)
    }
}

fn prefixed(hasher: &mut Sha256, text: &str) -> Result<(), DigestError> {
    let length = u32::try_from(text.len()).map_err(|_| DigestError::TooLong)?;
    hasher.update(length.to_be_bytes());
    hasher.update(text.as_bytes());
    Ok(())
}

impl PartialEq for ArgsDigest {
    /// Constant time: every byte is looked at, whatever the first difference is.
    fn eq(&self, other: &Self) -> bool {
        self.0
            .iter()
            .zip(other.0.iter())
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
    }
}

impl Eq for ArgsDigest {}

impl std::fmt::Debug for ArgsDigest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ArgsDigest({}..)", self.prefix())
    }
}

impl std::fmt::Display for ArgsDigest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..", self.prefix())
    }
}

/// The first four bytes of `bytes` as hex: all that any debug or display output of this module shows.
pub(super) fn hex_prefix(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().take(4).fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}
