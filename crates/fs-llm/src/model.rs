//! One model as catalog data, its prices, and the port that lists a provider's models.
//!
//! Pattern: Value Objects + Strategy (`ModelCatalogSource`: list the models a provider offers today; a refused provider leaves
//! the old data in place, marked stale). Nothing here is a constant: ids, sizes, prices and abilities come from the catalog.

use async_trait::async_trait;
use fs_kernel_types::Measure;

use crate::names::{AbilityName, ModelName};
use crate::stop::TransportRefusal;

/// Pattern: Value Object - what one token costs, in money (`Measure` with an ISO 4217 unit, exact decimal). A rate the
/// provider does not give is `None`: a cost that cannot be computed counts as the reservation, never as zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Price {
    input: Measure,
    output: Measure,
    cache_read: Option<Measure>,
    cache_write: Option<Measure>,
}

impl Price {
    /// The price of one input token (cache reads and writes NOT included) and one output token.
    #[must_use]
    pub fn new(input_token: Measure, output_token: Measure) -> Self {
        Self {
            input: input_token,
            output: output_token,
            cache_read: None,
            cache_write: None,
        }
    }

    /// The same price, with what a cache read and a cache write token cost.
    #[must_use]
    pub fn with_cache(mut self, read: Measure, write: Measure) -> Self {
        self.cache_read = Some(read);
        self.cache_write = Some(write);
        self
    }

    /// The same price with a cache READ rate only (a half-priced cache: the cache write is not priced, so a reservation cannot
    /// be told and answers `PriceMissing`).
    #[must_use]
    pub fn with_cache_read(mut self, read: Measure) -> Self {
        self.cache_read = Some(read);
        self
    }

    /// One input token.
    #[must_use]
    pub fn input_token(&self) -> &Measure {
        &self.input
    }

    /// One output token.
    #[must_use]
    pub fn output_token(&self) -> &Measure {
        &self.output
    }

    /// One cache read token; `None` = not priced.
    #[must_use]
    pub fn cache_read_token(&self) -> Option<&Measure> {
        self.cache_read.as_ref()
    }

    /// One cache write token; `None` = not priced.
    #[must_use]
    pub fn cache_write_token(&self) -> Option<&Measure> {
        self.cache_write.as_ref()
    }
}

/// Pattern: Value Object - one entry of the model catalog (`ai.*` packages): id, sizes, abilities, price. All of it is data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelEntry {
    name: ModelName,
    context_tokens: u64,
    max_output_tokens: u64,
    abilities: Vec<AbilityName>,
    price: Option<Price>,
}

impl ModelEntry {
    /// The model `name` with its context size and output cap (tokens), no ability, no price yet.
    #[must_use]
    pub fn new(name: ModelName, context_tokens: u64, max_output_tokens: u64) -> Self {
        Self {
            name,
            context_tokens,
            max_output_tokens,
            abilities: Vec::new(),
            price: None,
        }
    }

    /// The same entry with an ability.
    #[must_use]
    pub fn with_ability(mut self, ability: AbilityName) -> Self {
        self.abilities.push(ability);
        self
    }

    /// The same entry with its price.
    #[must_use]
    pub fn with_price(mut self, price: Price) -> Self {
        self.price = Some(price);
        self
    }

    /// The model id.
    #[must_use]
    pub fn name(&self) -> &ModelName {
        &self.name
    }

    /// The largest context, in tokens: also the most input one ask can have.
    #[must_use]
    pub fn context_tokens(&self) -> u64 {
        self.context_tokens
    }

    /// The most output tokens the model gives.
    #[must_use]
    pub fn max_output_tokens(&self) -> u64 {
        self.max_output_tokens
    }

    /// The abilities.
    #[must_use]
    pub fn abilities(&self) -> &[AbilityName] {
        &self.abilities
    }

    /// The price; `None` = the provider gave none.
    #[must_use]
    pub fn price(&self) -> Option<&Price> {
        self.price.as_ref()
    }
}

/// Pattern: Strategy - list the models a provider offers today (feeds the registry). A refused provider is a
/// `TransportRefusal`; the caller keeps the old data and marks it stale.
#[async_trait]
pub trait ModelCatalogSource: Send + Sync {
    /// The models on offer now.
    ///
    /// # Errors
    /// [`TransportRefusal`]: the provider refused or could not be reached.
    async fn models(&self) -> Result<Vec<ModelEntry>, TransportRefusal>;
}
