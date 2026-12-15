//! Pattern: Value object (Newtype) – names for a kind of signature and for a key; neither carries key material.

/// A kind of signature, by name. An open set: a new kind is a new name plus a new [`Signer`](crate::Signer) object,
/// never a new variant here. The constants are the kinds in use or planned today.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignatureKind(String);

impl SignatureKind {
    /// The packager needs no signature of its own (e.g. a plain archive whose proof is the detached OpenPGP file).
    pub const NONE: &'static str = "none";
    /// Detached OpenPGP signature next to the file (`.asc`); today's release and catalog signature.
    pub const OPENPGP_DETACHED: &'static str = "openpgp-detached";
    /// Windows Authenticode, embedded (msi, exe).
    pub const AUTHENTICODE: &'static str = "authenticode";
    /// Apple code signature with notarisation, embedded (dmg, ipa). One Apple identity serves both.
    pub const APPLE_CODESIGN: &'static str = "apple-codesign";
    /// Ed25519 (RFC 8032) over a message in memory: the key type of a device proof. Read by a
    /// [`MessageVerifier`](crate::MessageVerifier), never by a file [`Verifier`](crate::Verifier).
    pub const ED25519: &'static str = "ed25519";
    /// Android APK signature scheme, embedded (apk, aab).
    pub const ANDROID_APK: &'static str = "android-apk";

    /// A kind by name (lower case, digits and `-`).
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        plain(name).then(|| Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// True for [`Self::NONE`].
    #[must_use]
    pub fn is_none(&self) -> bool {
        self.0 == Self::NONE
    }
}

/// The NAME of a key (`release`, `apple-identity`, `catalog`), resolved by the signer object from configuration and
/// its key store. Another community sets other names or other stores in its configuration; no type changes.
/// It is a reference and nothing else: no key bytes, no passphrase, no path to a key file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyRef(String);

impl KeyRef {
    /// A key name (lower case, digits and `-`).
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        plain(name).then(|| Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn plain(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-')
}
