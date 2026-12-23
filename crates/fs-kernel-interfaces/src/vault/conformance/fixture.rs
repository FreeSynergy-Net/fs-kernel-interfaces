//! What a vault under test offers to the rows.
//!
//! Pattern: Abstract Factory - the kit gives a [`VaultWorld`] (plain values), an implementor builds its vault over it.

use std::rc::Rc;

pub use fs_kernel_fixture_kit::Report;
use fs_kernel_types::SecretId;
use fs_kernel_types::contract_name::ProviderName;

use crate::vault::{
    AccessName, EntryKind, FieldName, HostParts, HostVaultAccess, VaultAccess, VaultRoot,
    VaultRules,
};
use crate::vault_capnp::EntryState;

/// Pattern: Value Object - one entry the kit puts into the vault under test.
#[derive(Clone, Debug)]
pub struct WorldEntry {
    /// Its reference.
    pub id: SecretId,
    /// Its kind.
    pub kind: EntryKind,
    /// Where it is.
    pub state: EntryState,
    /// The access names the person agreed to.
    pub allowed: Vec<AccessName>,
}

/// Pattern: Parameter Object - what the vault under test holds: entries (every value is the canary), the modules its catalog
/// knows with their `runs_with`, and the person fields its catalog knows.
#[derive(Clone, Debug)]
pub struct VaultWorld {
    /// The entries.
    pub entries: Vec<WorldEntry>,
    /// The catalog: module and the entry kinds it runs with.
    pub runners: Vec<(ProviderName, Vec<EntryKind>)>,
    /// The catalog: package and field of the person fields.
    pub fields: Vec<(ProviderName, FieldName)>,
    /// The value of every entry: bytes no output may ever show.
    pub canary: Vec<u8>,
}

/// Pattern: Parameter Object - a vault opened over a world: one connection root, the pure rules, and a hand to end every lease's life.
pub struct OpenVault {
    /// The root of ONE connection.
    pub root: Rc<dyn VaultRoot>,
    /// The vault rules the service uses.
    pub rules: Box<dyn VaultRules>,
    /// Ends the life of every lease made so far (the permit profile's life is over).
    pub end_lease_life: Box<dyn Fn()>,
    /// A new connection root to the SAME vault state (every connection may `introduce` once).
    pub new_connection: Box<dyn Fn() -> Rc<dyn VaultRoot>>,
}

/// Pattern: Abstract Factory - how the kit reaches a vault under test.
pub trait VaultFixture {
    /// A vault over `world`.
    fn open(&self, world: &VaultWorld) -> OpenVault;

    /// The host decorator around `inner`. The default is the real [`HostVaultAccess`]; a mutant overrides it.
    fn host(&self, inner: Rc<dyn VaultAccess>, parts: HostParts) -> Rc<dyn VaultAccess> {
        Rc::new(HostVaultAccess::new(inner, parts))
    }
}
