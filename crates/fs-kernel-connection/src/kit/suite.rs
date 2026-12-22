//! The list of rows.
//!
//! Pattern: Abstract Factory - a suite makes its rows; the frame never knows the standard.

use fs_kernel_types_conformance::{Rule, Suite, SuiteId};

use super::Fixture;
use super::answer_rows::{Answer, NoCredentialSent};
use super::cache_rows::{Expires, OfflineAged};
use super::range_rows::{Capped, Honoured, Outside, WholeBody, WrongLength};
use super::refusal_rows::{
    AnyLinkLocal, AnyLoopback, Backslash, CredentialEntry, HttpsOnly, IdnaHost, Limited,
    LocalNat64, PercentHost, PrivateAddress, RedirectHttp, RedirectOffList, RelayAnycast, SizeCap,
    TimeCap, TrailingDot, Unresolved,
};

/// The rows K1 to K26, for every implementation of `Fetch`.
#[derive(Clone, Copy, Debug)]
pub struct FetchSuite;

impl<F: Fixture> Suite<F> for FetchSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("connection-fetch")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Answer),
            Box::new(RedirectOffList),
            Box::new(RedirectHttp),
            Box::new(PrivateAddress),
            Box::new(AnyLoopback),
            Box::new(AnyLinkLocal),
            Box::new(LocalNat64),
            Box::new(RelayAnycast),
            Box::new(HttpsOnly),
            Box::new(SizeCap),
            Box::new(TimeCap),
            Box::new(Backslash),
            Box::new(PercentHost),
            Box::new(IdnaHost),
            Box::new(TrailingDot),
            Box::new(Unresolved),
            Box::new(Honoured),
            Box::new(Capped),
            Box::new(WholeBody),
            Box::new(Outside),
            Box::new(WrongLength),
            Box::new(Expires),
            Box::new(NoCredentialSent),
            Box::new(CredentialEntry),
            Box::new(Limited),
            Box::new(OfflineAged),
        ]
    }
}
