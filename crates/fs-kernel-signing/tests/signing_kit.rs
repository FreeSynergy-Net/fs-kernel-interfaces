//! The three signing kits run over in-memory fakes, and every row is proven to fail on a deliberately wrong one.
//! Pattern: Fake (test double) with switchable faults (the mutants).
#[path = "fakes/objects.rs"]
mod objects;

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_conformance::{Applied, Mutant, MutantId, Options, RuleId, Suite, prove, run};
use fs_kernel_signing::conformance::{
    SignerSuite, StageSuite, VerifierSuite, signer_rows as s, stage_rows as b, verifier_rows as v,
};
use objects::{Checker, Pen, Shelf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fault {
    None,
    KindNone,
    WrongProof,
    SkipsDigest,
    AnySignature,
    TrustsRequestHash,
    UnsignedPasses,
    TrustsForeign,
    UnreadablePasses,
    SignsUnknownKey,
    SignsOtherHash,
    LeaksSecret,
    HandsOutAnything,
    HandsOutNothing,
    KeepsTaken,
}

/// One wrong behaviour and the row that must catch it.
struct Wrong(&'static str, Fault, RuleId);

macro_rules! mutant_of {
    ($fixture:ty) => {
        impl Mutant<$fixture> for Wrong {
            fn id(&self) -> MutantId {
                MutantId::new(self.0)
            }
            fn must_fail(&self) -> Vec<RuleId> {
                vec![self.2]
            }
            fn apply(&self, fixture: &mut $fixture) -> Applied {
                fixture.fault = self.1;
                Applied::Yes
            }
        }
    };
}
mutant_of!(Checker);
mutant_of!(Pen);
mutant_of!(Shelf);

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the doubles never wait"),
    }
}

/// The right fake conforms, and every row is caught by one of the wrong ones.
fn proven<F: 'static>(suite: &dyn Suite<F>, fresh: fn() -> F, wrong: Vec<Wrong>)
where
    Wrong: Mutant<F>,
{
    let report = now(run(suite, &mut fresh(), &Options::default()));
    assert!(
        report.is_conformant() && report.skipped.is_empty(),
        "{report:?}"
    );
    let mutants: Vec<Box<dyn Mutant<F>>> = wrong
        .into_iter()
        .map(|w| Box::new(w) as Box<dyn Mutant<F>>)
        .collect();
    let proof = now(prove(
        suite,
        &move || Box::new(fresh()),
        &mutants,
        &Options::default(),
    ));
    assert!(proof.is_proven(), "{proof:?}");
}

#[test]
fn the_verifier_kit() {
    proven(
        &VerifierSuite,
        Checker::new,
        vec![
            Wrong("kind-none", Fault::KindNone, v::NOT_NONE),
            Wrong("wrong-proof", Fault::WrongProof, v::PROOF),
            Wrong("skips-digest", Fault::SkipsDigest, v::DIGEST),
            Wrong("any-signature", Fault::AnySignature, v::TAMPERED),
            Wrong("trusts-request-hash", Fault::TrustsRequestHash, v::CHANGED),
            Wrong("unsigned-passes", Fault::UnsignedPasses, v::UNSIGNED),
            Wrong("trusts-foreign", Fault::TrustsForeign, v::FOREIGN),
            Wrong("unreadable-passes", Fault::UnreadablePasses, v::GONE),
        ],
    );
}

#[test]
fn the_signer_kit() {
    proven(
        &SignerSuite,
        Pen::new,
        vec![
            Wrong("kind-none", Fault::KindNone, s::NOT_NONE),
            Wrong("signs-unknown", Fault::SignsUnknownKey, s::UNKNOWN_KEY),
            Wrong("signs-other-hash", Fault::SignsOtherHash, s::DIGEST),
            Wrong("leaks-secret", Fault::LeaksSecret, s::NO_SECRET),
        ],
    );
}

#[test]
fn the_byte_stage_kit() {
    proven(
        &StageSuite,
        Shelf::new,
        vec![
            Wrong("hands-out-anything", Fault::HandsOutAnything, b::NEVER),
            Wrong("hands-out-nothing", Fault::HandsOutNothing, b::OWN_HASH),
            Wrong("keeps-taken", Fault::KeepsTaken, b::TAKEN),
        ],
    );
}
