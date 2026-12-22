//! The vault access that gives nothing.
//!
//! Pattern: Null Object - what a seat, run, workflow step, description or MCP front without a door holds: every method answers `no-access`,
//! `list` and `meta` included (labels are data too).

use async_trait::async_trait;
use fs_kernel_types::{Secret, SecretId};

use super::{
    AccessName, EntryMeta, Lease, NewEntry, Purpose, SecretField, VaultAccess, VaultDenied,
};
use crate::object::Stamped;

/// Pattern: Null Object - always no. The answer carries no label, kind or id.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoVaultAccess;

#[async_trait(?Send)]
impl VaultAccess for NoVaultAccess {
    async fn lease(&self, _: &SecretId, _: &Purpose, _: &Stamped) -> Result<Lease, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn show_once(&self, _: &SecretId, _: &Stamped) -> Result<Secret<Vec<u8>>, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn input(&self, _: &NewEntry, _: &Stamped) -> Result<SecretField, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn generate(&self, _: &NewEntry, _: u16, _: &Stamped) -> Result<SecretId, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn rotate(&self, _: &SecretId, _: &Stamped) -> Result<SecretField, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn confirm(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn cancel_rotate(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn disable(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn enable(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn forget(&self, _: &SecretId, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn meta(&self, _: &SecretId, _: &Stamped) -> Result<EntryMeta, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn list(&self, _: &Stamped) -> Result<Vec<EntryMeta>, VaultDenied> {
        Err(VaultDenied::no_access())
    }

    async fn allow(&self, _: &SecretId, _: &AccessName, _: &Stamped) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }
}
