//! What fs-groups consumes from fs-people besides the person directory: the AI/supervision marks and the role book.
//!
//! The person directory itself is NOT stood in for here any more: its consumer role is
//! `fs_kernel_person_directory::PersonLookup` (find by address, propose, display).
//!
//! Pattern: Adapter (the AI mark and the role book at the border, behind traits).

use super::shared::PersonRef;
use super::{Result, RoleRef};
use async_trait::async_trait;

/// Pattern: Adapter - whether a person is an AI (ADR 0054, 0076: the mark lives in fs-people). `None` = not known;
/// then the person counts like an AI for admin rules (when in doubt, no). `Some(false)` only when it is known to be
/// a human. In fs-people only a human sets the mark, never the marked person, and every change triggers a new
/// evaluation (memberships of the AI no longer count, `InForce::KindMismatch`). Limit (ADR 0054): a mark protects
/// only against honest AIs; an attacker does not mark itself.
#[async_trait]
pub trait PersonFacts: Send + Sync {
    async fn is_agent(&self, person: &PersonRef) -> Result<Option<bool>>;
    /// Whether the account is supervised (ADR 0095 item 14, fs-people delivers the supervision). `None` = not known
    /// or not readable: treated like `Some(true)` for operators (when in doubt, no). For owners the contract does not
    /// ask for supervision yet (ADR 0095 item 14, `SupervisedCannotOwn`: open).
    async fn is_supervised(&self, person: &PersonRef) -> Result<Option<bool>>;
}

/// One role of the role book (SKOS / `org:Role`, ADR 0052).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoleInfo {
    pub role: RoleRef,
    /// Display name in the person's language (fs-people delivers the translation, ADR 0057).
    pub label: String,
    /// Admin role: never for an AI or an unknown person (ADR 0056).
    pub admin: bool,
}

/// Pattern: Adapter - roles that can be given in groups (defined in fs-people, ADR 0052).
#[async_trait]
pub trait RoleBook: Send + Sync {
    /// All roles for the picker, in the order of the role book.
    async fn roles(&self) -> Result<Vec<RoleInfo>>;
    /// One role; `None` when the role book does not (or no longer) know it (shown as the reference itself).
    async fn role(&self, role: &RoleRef) -> Result<Option<RoleInfo>>;
}
