//! The provider as data: a name and where it runs.
//!
//! Pattern: Value Object. No provider is in the contract: Anthropic, an OpenAI-compatible server, a local engine and a bridge are
//! implementers behind the registry; this key only names them.

use crate::names::ProviderName;

/// Where a provider runs.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Where {
    /// On this machine: data does not leave it.
    Local,
    /// Somewhere else: data leaves this machine.
    Remote,
}

impl Where {
    /// Whether data handed to this provider stays on this machine. The ONE fail-closed reader: only `Local` says yes, a
    /// place this version does not know counts as leaving.
    #[must_use]
    pub fn stays_here(self) -> bool {
        matches!(self, Self::Local)
    }
}

/// Pattern: Value Object - the key of a provider in the registry: its name and where it runs (data, never a constant).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProviderKey {
    name: ProviderName,
    place: Where,
}

impl ProviderKey {
    /// The provider `name` that runs at `place`.
    #[must_use]
    pub fn new(name: ProviderName, place: Where) -> Self {
        Self { name, place }
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &ProviderName {
        &self.name
    }

    /// Where it runs (`where` of the paper; a keyword in Rust).
    #[must_use]
    pub fn place(&self) -> Where {
        self.place
    }
}
