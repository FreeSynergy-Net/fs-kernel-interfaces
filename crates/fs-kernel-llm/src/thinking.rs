//! A thinking block of the model, with the token that lets a provider take it back.
//!
//! Pattern: Value Object. Some providers require the signature or the redacted block back UNCHANGED in the next request; the
//! session keeps the block with the assistant turn, and it goes back only to the provider and model it came from.

use crate::names::ModelName;
use crate::provider::ProviderKey;
use crate::text::Text;

/// What a thinking block is.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThinkingKind {
    /// A summary the person may read.
    Summary,
    /// Redacted by the provider: no readable text, only the token.
    Redacted,
}

/// Pattern: Value Object - opaque data a provider wants back unchanged, BOUND to the provider and the model that made it. Never
/// shown or logged as text (`Debug` shows the length only); the contract never reads it.
#[derive(Clone, PartialEq, Eq)]
pub struct ReplayToken {
    provider: ProviderKey,
    model: ModelName,
    data: String,
}

impl ReplayToken {
    /// The data exactly as `provider` gave it for `model`.
    #[must_use]
    pub fn new(provider: ProviderKey, model: ModelName, data: &str) -> Self {
        Self {
            provider,
            model,
            data: data.to_owned(),
        }
    }

    /// The data, for the adapter that replays it (use [`Thinking::replay_for`], which checks the binding).
    #[must_use]
    pub fn data(&self) -> &str {
        &self.data
    }
}

impl std::fmt::Debug for ReplayToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ReplayToken(<{} bytes>)", self.data.len())
    }
}

/// Pattern: Value Object - one thinking block: its text (empty when redacted), its kind and its replay token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thinking {
    text: Text,
    kind: ThinkingKind,
    replay: Option<ReplayToken>,
}

impl Thinking {
    /// A block of `kind` with `text`, no token.
    #[must_use]
    pub fn new(kind: ThinkingKind, text: Text) -> Self {
        Self {
            text,
            kind,
            replay: None,
        }
    }

    /// The same block with the token of its provider and model.
    #[must_use]
    pub fn with_replay(mut self, replay: ReplayToken) -> Self {
        self.replay = Some(replay);
        self
    }

    /// The text.
    #[must_use]
    pub fn text(&self) -> &Text {
        &self.text
    }

    /// The kind.
    #[must_use]
    pub fn kind(&self) -> ThinkingKind {
        self.kind
    }

    /// The data to send back, ONLY when this block came from this provider AND this model. Otherwise `None`: the block is
    /// dropped on a provider or model switch, never forwarded.
    #[must_use]
    pub fn replay_for(&self, provider: &ProviderKey, model: &ModelName) -> Option<&str> {
        self.replay
            .as_ref()
            .filter(|t| &t.provider == provider && &t.model == model)
            .map(ReplayToken::data)
    }
}
