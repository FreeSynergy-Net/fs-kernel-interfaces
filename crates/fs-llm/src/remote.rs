//! What may leave the machine: the host's predicate over kinds, and the fail-closed rule around it.
//!
//! Pattern: Specification (the host supplies the predicate) + fail closed: no predicate, or a kind the predicate does not know,
//! is NOT remote-safe. Local providers are never asked.

use fs_kernel_types::KindName;

use crate::provider::ProviderKey;

/// Pattern: Specification - the host's answer to "may a result of this kind go to a remote provider?". Kinds the person marks
/// private, the vault and secrets are `false`; a kind the host does not know is `false` too.
pub trait RemoteSafety: Send + Sync {
    /// Whether a result of `kind` may be handed to a remote provider.
    fn kind_is_remote_safe(&self, kind: &KindName) -> bool;
}

/// Whether a result of `kind` may be handed to `provider` under `rule`. Local: yes. Remote: only when a rule exists AND says yes.
#[must_use]
pub fn may_hand_over(
    provider: &ProviderKey,
    kind: &KindName,
    rule: Option<&dyn RemoteSafety>,
) -> bool {
    provider.place().stays_here() || rule.is_some_and(|rule| rule.kind_is_remote_safe(kind))
}
