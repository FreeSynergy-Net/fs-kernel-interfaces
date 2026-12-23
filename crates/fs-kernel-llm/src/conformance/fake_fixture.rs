//! The fixture of the fake: transports and a gate with one optional fault.
//!
//! Pattern: Object Mother over the fakes.

use super::fake::{FakeTransport, RefusingTransport};
use super::fake_gate::ReferenceGate;
use super::faults::{Fault, GateFault};
use super::fixture::{GateSetup, GateUnderTest, Script, ScriptedTransport, TransportFixture};
use super::kit_data::provider;
use crate::{ModelTransport, Where};

/// The fixture of the fake transport and the reference gate; each may carry one fault.
#[derive(Clone, Copy, Debug, Default)]
pub struct FakeFixture {
    /// The fault of the transport.
    pub fault: Option<Fault>,
    /// The fault of the gate.
    pub gate_fault: Option<GateFault>,
}

impl FakeFixture {
    /// A fixture whose transport has `fault`.
    #[must_use]
    pub fn with_fault(fault: Fault) -> Self {
        Self {
            fault: Some(fault),
            gate_fault: None,
        }
    }

    /// A fixture whose gate has `fault`.
    #[must_use]
    pub fn with_gate_fault(fault: GateFault) -> Self {
        Self {
            fault: None,
            gate_fault: Some(fault),
        }
    }
}

impl TransportFixture for FakeFixture {
    fn transport(&self, script: Script) -> Box<dyn ScriptedTransport> {
        Box::new(FakeTransport::new(script, self.fault))
    }

    fn refusing(&self, canary: &str) -> Box<dyn ModelTransport> {
        Box::new(RefusingTransport::new(
            provider("refusing", Where::Remote),
            canary,
            self.fault,
        ))
    }

    fn gate(&self, setup: &GateSetup) -> Box<dyn GateUnderTest> {
        Box::new(ReferenceGate::new(setup.clone(), self.gate_fault))
    }
}
