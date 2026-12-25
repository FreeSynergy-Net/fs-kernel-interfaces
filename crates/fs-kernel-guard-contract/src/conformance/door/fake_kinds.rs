//! The in-memory kinds data the rows build seats from.
//!
//! Pattern: Fake (a directory of kinds with a few fixed entries).

use fs_kernel_actor_kinds::{
    Ability, AbilityKey, ActorKindKey, KindDirectory, KindGraph, ResolvedKind,
};
use fs_kernel_types::CheckedName;

/// Pattern: Fake - a directory that knows `core.ai`, a kind that extends it (`test.helper-ai`), and two kinds that are no AI
/// (`core.bot`, `core.service`). Any other word is unknown.
pub struct FakeKindDirectory {
    kinds: Vec<ResolvedKind>,
}

/// The key of a kind of the fake directory; the text must be a valid key.
fn key(text: &str) -> ActorKindKey {
    ActorKindKey::parse(text).expect("an actor kind key")
}

impl FakeKindDirectory {
    /// The directory with its four kinds.
    #[must_use]
    pub fn standard() -> Self {
        let top = ActorKindKey::top();
        Self {
            kinds: vec![
                ResolvedKind::of(ActorKindKey::ai()).descending_from([top.clone()]),
                ResolvedKind::of(key("test.helper-ai"))
                    .descending_from([ActorKindKey::ai(), top.clone()]),
                ResolvedKind::of(key("core.bot")).descending_from([top.clone()]),
                ResolvedKind::of(key("core.service")).descending_from([top]),
            ],
        }
    }
}

impl KindDirectory for FakeKindDirectory {
    fn resolve(&self, kind: &ActorKindKey) -> Option<&ResolvedKind> {
        self.kinds.iter().find(|known| known.key() == kind)
    }

    fn ability(&self, _: &AbilityKey) -> Option<&dyn Ability> {
        None
    }

    fn graph(&self) -> KindGraph {
        KindGraph::default()
    }
}
