//! What the provider reports about a turn: usage and the life of the cache. Reported, never estimated.
//!
//! Pattern: Value Objects with an explicit `Unknown` (shown as "not known"). Nothing here guesses. "Input tokens" means ONE thing:
//! the input tokens WITHOUT the cache tokens, when the adapter says `CachedInInput::Excluded`; a provider that counts cache reads
//! inside its input says `Included`; a provider that does not say leaves `Unknown` and the cost settles at the reservation.

use std::time::Duration;

/// Whether the cache tokens are counted inside the input tokens.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CachedInInput {
    /// Not said, or unclear: the cost settles at the reservation (over-counts, never under).
    #[default]
    Unknown,
    /// The input count holds the cache reads (they are part of it).
    Included,
    /// The input count is without the cache tokens.
    Excluded,
}

/// Pattern: Value Object - the token counts the provider reported for a turn (so far, or in all). Every count is optional: one the
/// provider did not give is `None`, never 0 and never a guess.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    input: Option<u64>,
    output: Option<u64>,
    cache_read: Option<u64>,
    cache_write: Option<u64>,
    cached_in_input: CachedInInput,
}

impl Tokens {
    /// Nothing reported yet.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The same counts with the input tokens.
    #[must_use]
    pub fn with_input(mut self, input: u64) -> Self {
        self.input = Some(input);
        self
    }

    /// The same counts with the output tokens.
    #[must_use]
    pub fn with_output(mut self, output: u64) -> Self {
        self.output = Some(output);
        self
    }

    /// The same counts with the cache tokens read and written (a provider without a cache reports `0`, `0`) and how the input counts them.
    #[must_use]
    pub fn with_cache(mut self, read: u64, write: u64, inside: CachedInInput) -> Self {
        self.cache_read = Some(read);
        self.cache_write = Some(write);
        self.cached_in_input = inside;
        self
    }

    /// Input tokens; `None` = not reported.
    #[must_use]
    pub fn input(&self) -> Option<u64> {
        self.input
    }

    /// Output tokens; `None` = not reported.
    #[must_use]
    pub fn output(&self) -> Option<u64> {
        self.output
    }

    /// Tokens read from the cache; `None` = not reported.
    #[must_use]
    pub fn cache_read(&self) -> Option<u64> {
        self.cache_read
    }

    /// Tokens written to the cache; `None` = not reported.
    #[must_use]
    pub fn cache_write(&self) -> Option<u64> {
        self.cache_write
    }

    /// How the input count treats the cache tokens.
    #[must_use]
    pub fn cached_in_input(&self) -> CachedInInput {
        self.cached_in_input
    }
}

/// What the provider said about usage.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Usage {
    /// The provider did not say: shown as "not known", counted at the reservation.
    Unknown,
    /// The counts the provider reported (some may still be `None`).
    Reported(Tokens),
}

impl Usage {
    /// The reported counts; `None` for everything else (including a kind this version does not know): fail closed.
    #[must_use]
    pub fn reported(&self) -> Option<&Tokens> {
        match self {
            Self::Reported(tokens) => Some(tokens),
            Self::Unknown => None,
        }
    }
}

/// How long a written cache stays warm.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheLife {
    /// The provider did not say.
    Unknown,
    /// The provider said it stays warm this long (from provider data, never a constant here).
    Lives(Duration),
}

impl CacheLife {
    /// The time it stays warm; `None` = not known (or a kind this version does not know).
    #[must_use]
    pub fn warm_for(&self) -> Option<Duration> {
        match self {
            Self::Lives(span) => Some(*span),
            Self::Unknown => None,
        }
    }
}
