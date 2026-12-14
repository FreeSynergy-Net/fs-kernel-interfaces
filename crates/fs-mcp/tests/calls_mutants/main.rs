//! Mutants of the fake: calls with ONE rule broken must make the conformance rules red.
//!
//! Pattern: Decorator (an object around the fake that breaks one thing) + Strategy (each mutant is a `Fault`).
//! Red when the rules stop noticing a broken rule.
#![cfg(all(feature = "conformance", feature = "generated"))]

mod broken;

use broken::Broken;
use capnp_compiler::mcpgen::rt::ToolSpec;
use fs_kernel_interfaces::module::{Actor, Context};
use fs_kernel_mcp::conformance::calls::{ConformanceFixture, Door, SensitiveTool, run_conformance};
use fs_kernel_mcp::fake::{FAKE_TOOLS, FakeCalls, FakeCallsFixture};
use fs_kernel_mcp::serve::{BotSeat, Calls, PersonSeat};
use serde_json::Value;

/// The ways to break the calls, each with the rule that must catch it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Fault {
    AnyToolRuns,
    FirstWordPrefix,
    CaseInsensitiveWords,
    FoundByNameOnly,
    FoundByWordsOnly,
    KeylessGate,
    PersonSeatAccepted,
    PersonRunRefused,
    ExtraWordsIgnored,
    MalformedAccepted,
    PanicsOnLongWord,
    LeaksIntoPlainPlace,
    ForgetsAfterFirstCall,
    LeaksToKeyless,
}

fn caught_by(fault: Fault) -> &'static str {
    match fault {
        Fault::AnyToolRuns
        | Fault::FirstWordPrefix
        | Fault::CaseInsensitiveWords
        | Fault::FoundByNameOnly
        | Fault::ExtraWordsIgnored
        | Fault::PanicsOnLongWord => "calls: a tool that is not declared has no command",
        Fault::FoundByWordsOnly => "calls: another name with the same words has no command",
        Fault::KeylessGate => "calls: a connection without a key never reaches the command",
        Fault::PersonSeatAccepted => "calls: a person's own seat is refused at startup",
        Fault::PersonRunRefused => "calls: a run on a person's seat is accepted at startup",
        Fault::MalformedAccepted => "calls: malformed arguments are refused",
        Fault::LeaksIntoPlainPlace | Fault::LeaksToKeyless => {
            "calls: a sensitive place is held back without its grant"
        }
        Fault::ForgetsAfterFirstCall => "calls: the same tool has the same answer",
    }
}

const ALL: [Fault; 14] = [
    Fault::AnyToolRuns,
    Fault::FirstWordPrefix,
    Fault::CaseInsensitiveWords,
    Fault::FoundByNameOnly,
    Fault::FoundByWordsOnly,
    Fault::KeylessGate,
    Fault::PersonSeatAccepted,
    Fault::PersonRunRefused,
    Fault::ExtraWordsIgnored,
    Fault::MalformedAccepted,
    Fault::PanicsOnLongWord,
    Fault::LeaksIntoPlainPlace,
    Fault::ForgetsAfterFirstCall,
    Fault::LeaksToKeyless,
];

/// The fake program, broken the way `fault` says.
struct Mutant(Fault);

impl ConformanceFixture for Mutant {
    fn calls(&self) -> Box<dyn Calls> {
        Box::new(Broken::new(self.0, FakeCalls::default()))
    }
    fn declared(&self) -> Vec<ToolSpec> {
        FAKE_TOOLS.to_vec()
    }
    fn door(&self) -> Box<dyn Door> {
        match self.0 {
            Fault::KeylessGate => Box::new(broken::NoGate),
            _ => FakeCallsFixture::default().door(),
        }
    }
    fn compose(&self, seat: &Context) -> Option<Result<Box<dyn Calls>, PersonSeat>> {
        match self.0 {
            // the check of the seat is gone: every seat is accepted
            Fault::PersonSeatAccepted => Some(Ok(self.calls())),
            // refuses by the actor alone, though a run on a person's seat is not a person in person
            Fault::PersonRunRefused if seat.actor() == Actor::Person => Some(Err(PersonSeat)),
            _ => Some(BotSeat::of(seat).map(|_| self.calls())),
        }
    }
    fn malformed_arguments(&self, tool: &ToolSpec) -> Option<Value> {
        FakeCallsFixture::default().malformed_arguments(tool)
    }
    fn sensitive(&self) -> Option<SensitiveTool> {
        FakeCallsFixture::default().sensitive()
    }
}

#[test]
fn every_mutant_is_caught_by_its_named_rule() {
    let clean = run_conformance(&FakeCallsFixture::default());
    assert!(clean.failures().is_empty(), "{:#?}", clean.failures());
    for fault in ALL {
        let report = run_conformance(&Mutant(fault));
        let rule = caught_by(fault);
        assert!(
            report.failures().iter().any(|f| f.starts_with(rule)),
            "{fault:?} was not caught by {rule:?}: {:#?}",
            report.failures()
        );
    }
}
