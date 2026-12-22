//! Pattern: Value Object under a Layer Supertype (`fs_kernel_types::contract_name::CheckedName`) – what a signature was made FOR,
//! checked once; the standard purposes are named data (`data/purposes.txt`), never an enum.

use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

/// The name of the notation that carries the purpose in a detached OpenPGP signature: a HASHED, NON-critical signature
/// notation (RFC 9580 section 5.2.3.24), so foreign tools ignore it and it cannot be changed without breaking the
/// signature. The domain part `freesynergy.net` is one the project controls (the notation namespace belongs to it).
/// Whoever writes the notation never marks it critical, or rpm, dnf and apt refuse the file.
pub const PURPOSE_NOTATION: &str = "purpose@freesynergy.net";

/// The purpose every EMBEDDED kind (Authenticode, Apple code signature, Android APK, rpm header) carries implicitly:
/// the platform defines such a signature as code signing of a package.
const EMBEDDED_PURPOSE: &str = "package";

const STANDARD: &str = include_str!("../data/purposes.txt");
const LONGEST: usize = 64;

/// What a signature was made for (`package`, `catalog`, `repo-metadata`, `release-index`): lower-case words joined by
/// `-`. The caller that knows what it signs sets it, the reader sets the one it EXPECTS; there is no default and no
/// "any". A purpose read from a signature is only ever compared with the expected one, never used to pick a code path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Purpose(String);

impl CheckedName for Purpose {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        if text.is_empty() {
            Err(TypeProblem::Empty)
        } else if text.len() > LONGEST {
            Err(TypeProblem::TooLong)
        } else if !words(text) {
            Err(TypeProblem::Character)
        } else {
            Ok(Self(text.to_owned()))
        }
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

fn words(text: &str) -> bool {
    text.split('-').all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

impl std::fmt::Display for Purpose {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Purpose {
    /// The standard purposes, in the order of `data/purposes.txt`.
    #[must_use]
    pub fn standard() -> Vec<Self> {
        STANDARD
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .filter_map(|line| Self::parse(line).ok())
            .collect()
    }

    /// The implicit purpose of an embedded kind.
    ///
    /// # Panics
    /// Never for the shipped data; a build whose data lacks the entry fails its own tests.
    #[must_use]
    pub fn embedded() -> Self {
        Self::parse(EMBEDDED_PURPOSE).expect("the embedded purpose is a valid name")
    }

    /// Tell, don't ask: can an EMBEDDED kind carry this purpose? A signer of such a kind refuses any other with
    /// `SignError::Refused`, and its verifier refuses a request that expects another.
    #[must_use]
    pub fn fits_embedded(&self) -> bool {
        self.0 == EMBEDDED_PURPOSE
    }
}
