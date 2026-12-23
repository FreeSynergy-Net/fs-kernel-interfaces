//! What the machine is, as the picking of a family reads it.
//!
//! Pattern: Value Object - read once at start. Moved from `fs-kernel-interfaces` (`object::Host`) so this crate is a leaf; the
//! old type stays there until the last consumer has switched (K2), and its `Value` facts map one to one to [`HostFact`].

/// One fact about the host: a name and its text (`os-release.id` = `fedora`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostFact {
    /// The fact name.
    pub name: String,
    /// The fact as text.
    pub text: String,
}

impl HostFact {
    /// The fact `name` with the text `text`.
    #[must_use]
    pub fn new(name: &str, text: &str) -> Self {
        Self {
            name: name.into(),
            text: text.into(),
        }
    }
}

/// Pattern: Value Object - what the machine is; read once at start.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Host {
    /// The platform triplet (`x86_64-unknown-linux-gnu`).
    pub triplet: String,
    /// More facts by name (`os-release.id`, `os-release.id-like`, `package-manager`), as text. `os-release.id` is the `ID` of
    /// the os-release file and nothing else; `os-release.id-like` holds the words of `ID_LIKE`, separated by spaces. A family
    /// that asks for a distro (`debian`, `fedora`) reads both, so it also fits the systems derived from it.
    pub facts: Vec<HostFact>,
}

impl Host {
    /// The host `triplet` with `facts`.
    #[must_use]
    pub fn new(triplet: &str, facts: Vec<HostFact>) -> Self {
        Self {
            triplet: triplet.into(),
            facts,
        }
    }
}
