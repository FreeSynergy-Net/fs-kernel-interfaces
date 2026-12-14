//! The runner of the conformance rules.
//!
//! Pattern: Template method (a fixed list of rule groups, each one checked against the objects under test).

use super::cx::Cx;
use super::{
    ConformanceFixture, rules_proof, rules_purpose, rules_sign, rules_stage, rules_tamper,
    rules_verify,
};
use fs_kernel_fixture_kit::Report;

/// Run ALL rules against the signer, the verifier and the stage.
pub fn run_conformance(fixture: &dyn ConformanceFixture) -> Report {
    let mut cx = Cx::new(fixture);
    rules_sign::rules(&mut cx);
    rules_verify::rules(&mut cx);
    rules_tamper::rules(&mut cx);
    rules_stage::rules(&mut cx);
    rules_proof::rules(&mut cx);
    rules_purpose::rules(&mut cx);
    cx.into_report()
}
