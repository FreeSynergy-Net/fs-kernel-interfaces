//! What a transport (and a gate) under test offers to the rules.
//!
//! Pattern: Adapter (the rules talk to these traits, an implementor adapts itself to them). The `Script` says what the PROVIDER
//! will do; the `Observation` says what the transport did about it.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use fs_kernel_interfaces::object::Permit;
use fs_kernel_types::{BasicRules, CommandKey, Monotonic};

pub use fs_kernel_fixture_kit::Report;

use crate::{
    AuditLine, ModelTransport, ProviderKey, StopReason, ToolCatalog, ToolGate, ToolResult,
    TransportRefusal, TurnMessage, Usage,
};

/// A clock the rules step by hand.
#[derive(Debug, Default)]
pub struct KitClock(AtomicU64);

impl KitClock {
    /// Step the clock forward.
    pub fn advance(&self, by: Duration) {
        self.0.fetch_add(
            u64::try_from(by.as_millis()).unwrap_or(u64::MAX),
            Ordering::SeqCst,
        );
    }
}

impl Monotonic for KitClock {
    fn elapsed(&self) -> Duration {
        Duration::from_millis(self.0.load(Ordering::SeqCst))
    }
}

/// One thing the provider does, in order.
#[non_exhaustive]
#[derive(Clone, Debug)]
pub enum Part {
    /// A text delta.
    Text(String),
    /// A thinking block with the replay data the provider wants back.
    Thinking(String, Option<String>),
    /// A complete tool call: id, command, arguments (path, text).
    ToolCall(String, CommandKey, Vec<(String, String)>),
    /// A tool call whose arguments are no valid JSON.
    InvalidToolArgs(String),
    /// A tool call whose name was never offered.
    UnknownTool(String),
    /// The final usage.
    UsageFinal(Usage),
    /// The stop.
    Stop(StopReason),
    /// A failure after which the stream ends.
    Fail(TransportRefusal),
    /// The connection closes without a stop.
    Close,
}

/// What the provider will do, for which provider, on which clock.
#[derive(Clone, Debug)]
pub struct Script {
    /// The provider the transport stands for (its place decides what may leave).
    pub provider: ProviderKey,
    /// The parts, in order.
    pub parts: Vec<Part>,
    /// The clock the transport must meter wall time with.
    pub clock: Arc<KitClock>,
}

/// What the transport did, as far as the rules can see.
#[derive(Clone, Debug, Default)]
pub struct Observation {
    /// Requests that reached the provider (made on the first poll).
    pub requests_sent: usize,
    /// Parts the provider delivered to the transport's consumer.
    pub delivered: usize,
    /// The provider request was cancelled when the stream was dropped.
    pub cancelled: bool,
    /// The transport kept sending or reading after the drop.
    pub continued: bool,
    /// How many times the same request was made.
    pub attempts: usize,
    /// The tool results as they went to the provider.
    pub results_sent: Vec<ToolResult>,
    /// The messages as they went to the provider.
    pub messages_sent: Vec<TurnMessage>,
}

/// Pattern: Adapter - a transport that plays a [`Script`] and can be looked into.
pub trait ScriptedTransport: ModelTransport {
    /// What happened so far.
    fn observed(&self) -> Observation;
}

/// The commands, rights and allows the gate rows run with.
#[derive(Clone)]
pub struct GateSetup {
    /// What the host declares about the commands.
    pub catalog: Arc<dyn ToolCatalog>,
    /// The permit profile of the run.
    pub permit: Permit,
    /// The words the AI actor has a right to within the run.
    pub actor_rights: Vec<CommandKey>,
    /// The words the person's Allow covers.
    pub person_allows: Vec<CommandKey>,
}

/// Pattern: Adapter - a gate the rules can look into.
pub trait GateUnderTest: ToolGate {
    /// The words that were run, in order.
    fn executed(&self) -> Vec<CommandKey>;
    /// The rules that were asked, in order (`profile`, `rights`, `human-only`, `allow`).
    fn rules_asked(&self) -> Vec<&'static str>;
    /// The audit lines written.
    fn audit_lines(&self) -> Vec<AuditLine>;
}

/// Pattern: Adapter - a way to get transports and a gate to test.
pub trait TransportFixture: Send + Sync {
    /// A transport that plays `script`.
    fn transport(&self, script: Script) -> Box<dyn ScriptedTransport>;
    /// A transport whose adapter holds the key `canary` and whose provider refuses it.
    fn refusing(&self, canary: &str) -> Box<dyn ModelTransport>;
    /// A gate over `setup`.
    fn gate(&self, setup: &GateSetup) -> Box<dyn GateUnderTest>;
}

/// The basic rules of the rows.
#[must_use]
pub fn kit_rules() -> BasicRules {
    BasicRules::standard()
}
