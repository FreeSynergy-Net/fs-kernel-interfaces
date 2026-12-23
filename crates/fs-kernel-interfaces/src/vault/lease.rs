//! The two one-use capabilities a vault access hands out.
//!
//! Pattern: Capability with RAII - a [`Lease`] is ONE use of a value: `material` takes `self`, so a second call does not compile;
//! dropping it releases it. The inner object is private to the type, so a fake needs no socket (review N1).

use std::fmt;

use async_trait::async_trait;
use fs_kernel_types::{Secret, SecretId};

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

    /// Takes the value, once, and also hands back the capability to CANCEL the entry it made (additive; the default stores the value like
    /// [`submit`](Self::submit) and hands back a capability that cancels nothing, the answer of a sink that does not offer cancel).
    async fn submit_pending(
        self: Box<Self>,
        value: Secret<Vec<u8>>,
    ) -> Result<(SecretId, PendingInput), VaultDenied> {
        let id = self.submit(value).await?;
        Ok((id, PendingInput::from_sink(Box::new(NoCancel))))
    }
}

/// Pattern: Strategy (the inner object of a [`PendingInput`]).
#[async_trait(?Send)]
pub trait PendingSink {
    /// Cancels the entry: only while it is still pending (never claimed, never expired), only through this capability. The value is
    /// wiped. One audit line.
    async fn cancel(self: Box<Self>) -> Result<(), VaultDenied>;
}

/// Pattern: Null Object - the cancel of a sink that has none: always `no-access`.
struct NoCancel;

#[async_trait(?Send)]
impl PendingSink for NoCancel {
    async fn cancel(self: Box<Self>) -> Result<(), VaultDenied> {
        Err(VaultDenied::no_access())
    }
}

/// Pattern: Capability - the right to CANCEL one entry that a dialog made and nobody has claimed yet. Held only by the adapter of that
/// dialog: holding it proves this connection made the entry, so no id is looked up and nobody else can cancel by guessing an id.
/// `cancel` takes `self` (one use). It cannot be cloned.
pub struct PendingInput {
    inner: Box<dyn PendingSink>,
}

impl PendingInput {
    /// A capability over `sink`.
    #[must_use]
    pub fn from_sink(sink: Box<dyn PendingSink>) -> Self {
        Self { inner: sink }
    }

    /// Cancel the pending entry and wipe its value. The answer is the same whatever the state of the entry.
    ///
    /// # Errors
    /// `no-access`: the entry is not pending any more (claimed, expired, cancelled) or this capability cancels nothing.
    pub async fn cancel(self) -> Result<(), VaultDenied> {
        self.inner.cancel().await
    }
}

impl fmt::Debug for PendingInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PendingInput(<hidden>)")
    }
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

    /// Stores the value and answers the id AND the capability to cancel the entry while it is pending (the dialog that made it
    /// cancels it when the person cancels, or the dialog is refused or dropped).
    ///
    /// # Errors
    /// A refusal of the vault (`bad-input`, `locked`).
    pub async fn submit_pending(
        self,
        value: Secret<Vec<u8>>,
    ) -> Result<(SecretId, PendingInput), VaultDenied> {
        self.inner.submit_pending(value).await
    }
}

impl fmt::Debug for SecretField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretField(<hidden>)")
    }
}
