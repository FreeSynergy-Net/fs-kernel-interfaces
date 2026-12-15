//! The two one-use capabilities a vault access hands out.
//!
//! Pattern: Capability with RAII - a [`Lease`] is ONE use of a value: `material` takes `self`, so a second call does not compile;
//! dropping it releases it. The inner object is private to the type, so a fake needs no socket (review N1).

use std::fmt;

use async_trait::async_trait;
use fs_types::{Secret, SecretId};

use super::VaultDenied;

/// Pattern: Strategy (the inner object of a [`Lease`]) - made by the vault client, or by a fake in a kit.
#[async_trait(?Send)]
pub trait LeaseSource {
    /// The value, once. After this call the source is gone.
    async fn material(self: Box<Self>) -> Result<Secret<Vec<u8>>, VaultDenied>;

    /// The lease was dropped unused: release it.
    fn release(&mut self);
}

/// Pattern: Capability with RAII - one use of one value, for the permitted runner only.
///
/// It cannot be cloned (a copy would be a second use):
///
/// ```compile_fail
/// fn two(lease: fs_kernel_interfaces::vault::Lease) {
///     let _copy = lease.clone();
/// }
/// ```
///
/// A second `material` does not compile (the first one consumed the lease):
///
/// ```compile_fail
/// async fn twice(lease: fs_kernel_interfaces::vault::Lease) {
///     let _a = lease.material().await;
///     let _b = lease.material().await;
/// }
/// ```
///
/// It cannot be shown with `{}`:
///
/// ```compile_fail
/// fn show(lease: &fs_kernel_interfaces::vault::Lease) -> String {
///     format!("{lease}")
/// }
/// ```
pub struct Lease {
    inner: Option<Box<dyn LeaseSource>>,
}

impl Lease {
    /// A lease over `source`.
    #[must_use]
    pub fn from_source(source: Box<dyn LeaseSource>) -> Self {
        Self {
            inner: Some(source),
        }
    }

    /// The value, once; wrap it at once and drop it afterwards.
    ///
    /// # Errors
    /// `lease-used`: it was used, or its life is over. `locked`: the vault was locked.
    pub async fn material(mut self) -> Result<Secret<Vec<u8>>, VaultDenied> {
        match self.inner.take() {
            Some(source) => source.material().await,
            None => Err(VaultDenied::because(super::VaultReason::LeaseUsed)),
        }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(source) = self.inner.as_mut() {
            source.release();
        }
    }
}

impl fmt::Debug for Lease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Lease(<hidden>)")
    }
}

/// Pattern: Strategy (the inner object of a [`SecretField`]).
#[async_trait(?Send)]
pub trait FieldSink {
    /// Takes the value, once.
    async fn submit(self: Box<Self>, value: Secret<Vec<u8>>) -> Result<SecretId, VaultDenied>;
}

/// Pattern: Capability - the secret field of a form takes ONE value: `submit` takes `self`.
///
/// ```compile_fail
/// fn two(field: fs_kernel_interfaces::vault::SecretField) {
///     let _copy = field.clone();
/// }
/// ```
pub struct SecretField {
    inner: Box<dyn FieldSink>,
}

impl SecretField {
    /// A field over `sink`.
    #[must_use]
    pub fn from_sink(sink: Box<dyn FieldSink>) -> Self {
        Self { inner: sink }
    }

    /// Stores the value and answers the id.
    ///
    /// # Errors
    /// A refusal of the vault (`bad-input`, `locked`).
    pub async fn submit(self, value: Secret<Vec<u8>>) -> Result<SecretId, VaultDenied> {
        self.inner.submit(value).await
    }
}

impl fmt::Debug for SecretField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretField(<hidden>)")
    }
}
