//! A rule of a kind.
//!
//! Pattern: Strategy - one rule, one object.

use fs_kernel_types::contract_name::CommandKey;

use crate::{ActorFacts, KindRuling, Step};

/// Pattern: Strategy - one rule of a kind for one command. Asking changes nothing.
pub trait KindRule: Send + Sync {
    /// The command it speaks about (`group.member.remove`, `actor.state.enter`, `actor.kind.enter`).
    fn command(&self) -> &CommandKey;

    /// What the rule says to `step` for this actor. A step it has nothing against is a plain yes.
    fn check(&self, actor: &dyn ActorFacts, step: &Step) -> KindRuling;
}
