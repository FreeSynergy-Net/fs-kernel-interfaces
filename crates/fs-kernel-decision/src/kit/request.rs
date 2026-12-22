//! The rows of the answer to a request: `request.*`.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`; the implementor hands answers and its codes.

use async_trait::async_trait;
use fs_kernel_types::Surroundings;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Suite, SuiteId, Verdict};

use super::KitCode;
use super::rows::{fail, fail_at};
use crate::{ReasonCode, RequestAnswer, Ruling, asks_confirm};

/// R1: a refusal always has a sentence to say (an empty text says the code).
pub const SAID_NEVER_EMPTY: RuleId = RuleId::new("request.said-never-empty");
/// R2: every code the refuser ships parses as a dotted word; a sentence is refused.
pub const CODE_IS_DOTTED: RuleId = RuleId::new("request.code-is-dotted");
/// R3: every ask-first answer waits for the `confirm` need.
pub const ASK_CARRIES_CONFIRM: RuleId = RuleId::new("request.ask-carries-confirm");

/// Pattern: Strategy - one refuser of requests, as the kit sees it.
pub trait RequestFixture {
    /// The answers it gives to its samples: at least one.
    fn answers(&self) -> Vec<RequestAnswer>;

    /// The codes it ships as data (written, to be parsed); may be empty.
    fn codes(&self) -> Vec<String>;

    /// The reader the sentences are shown to.
    fn around(&self) -> Surroundings;
}

struct SaidNeverEmpty;

#[async_trait(?Send)]
impl<F: RequestFixture> Rule<F> for SaidNeverEmpty {
    fn id(&self) -> RuleId {
        SAID_NEVER_EMPTY
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        let around = fixture.around();
        let answers = fixture.answers();
        if answers.is_empty() {
            return fail(KitCode::NoSamples);
        }
        for (at, answer) in answers.iter().enumerate() {
            if let Ruling::No(refusal) = answer
                && refusal.said(&around).trim().is_empty()
            {
                return fail_at(KitCode::EmptySaid, at);
            }
        }
        Verdict::Pass
    }
}

struct CodeIsDotted;

#[async_trait(?Send)]
impl<F: RequestFixture> Rule<F> for CodeIsDotted {
    fn id(&self) -> RuleId {
        CODE_IS_DOTTED
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        for (at, code) in fixture.codes().iter().enumerate() {
            if ReasonCode::parse(code).is_err() {
                return fail_at(KitCode::CodeNotDotted, at);
            }
        }
        for (at, answer) in fixture.answers().iter().enumerate() {
            if let Ruling::No(refusal) = answer
                && ReasonCode::parse(refusal.code().as_str()).is_err()
            {
                return fail_at(KitCode::CodeNotDotted, at);
            }
        }
        // The standard itself: a sentence is no code.
        if ReasonCode::parse("not a code, a sentence.").is_ok() {
            return fail(KitCode::CodeNotDotted);
        }
        Verdict::Pass
    }
}

struct AskCarriesConfirm;

#[async_trait(?Send)]
impl<F: RequestFixture> Rule<F> for AskCarriesConfirm {
    fn id(&self) -> RuleId {
        ASK_CARRIES_CONFIRM
    }

    async fn check(&self, fixture: &mut F, _: &Cx) -> Verdict {
        for (at, answer) in fixture.answers().iter().enumerate() {
            if matches!(answer, Ruling::NotYet(_)) && !asks_confirm(answer) {
                return fail_at(KitCode::AskWithoutConfirm, at);
            }
        }
        Verdict::Pass
    }
}

/// The rows R1 to R3, for every refuser of requests.
#[derive(Clone, Copy, Debug)]
pub struct RequestSuite;

impl<F: RequestFixture> Suite<F> for RequestSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("request")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(SaidNeverEmpty),
            Box::new(CodeIsDotted),
            Box::new(AskCarriesConfirm),
        ]
    }
}
