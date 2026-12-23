//! Who answers the offers.
//!
//! Pattern: Strategy - ONE method; the object host implements it over the resolved kind, the components and the workflow runner
//! only read the answer.

use fs_kernel_types::contract_name::KindName;

use super::{Offers, Reply};
use crate::module::RecordId;

/// Pattern: Value Object - what the offers are asked about: a kind, and one record of it (none: the offers of the kind itself,
/// e.g. `create`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OffersScope {
    kind: KindName,
    record: Option<RecordId>,
}

impl OffersScope {
    /// The offers of the kind itself.
    #[must_use]
    pub fn of_kind(kind: KindName) -> Self {
        Self { kind, record: None }
    }

    /// The offers of one record of the kind.
    #[must_use]
    pub fn of_record(kind: KindName, record: RecordId) -> Self {
        Self {
            kind,
            record: Some(record),
        }
    }

    /// The kind.
    #[must_use]
    pub fn kind(&self) -> &KindName {
        &self.kind
    }

    /// The record, if the scope is one record.
    #[must_use]
    pub fn record(&self) -> Option<&RecordId> {
        self.record.as_ref()
    }
}

/// Pattern: Strategy - the one place a frontend asks what may be done with a kind or record. The answer is for the connection
/// that asks (its rights, never a rights argument the caller picks), resolved once; asking changes nothing. An unknown kind
/// answers [`Offers::none`], and so does a record the asker may not see: the two answers are equal, so asking is no oracle
/// for what exists (kit row OF8).
pub trait OffersSource {
    /// The offers for `scope`.
    fn offers(&self, scope: &OffersScope) -> Reply<'_, Offers>;
}
