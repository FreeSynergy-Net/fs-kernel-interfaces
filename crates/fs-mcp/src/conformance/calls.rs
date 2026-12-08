//! The row of `Calls`: a tool without a command is not run.
//!
//! Pattern: Strategy - each implementor supplies its calls behind [`CallsFixture`].

use capnp_compiler::cligen::rt::{Output, Value};
use capnp_compiler::mcpgen::rt::ToolSpec;
use fs_conformance::{Rule, Suite, SuiteId};

use super::row::{Checked, hold, row};
use crate::serve::input::JsonInput;
use crate::serve::{Calls, Connection};

/// Pattern: Strategy - one implementor of [`Calls`], as the kit sees it.
pub trait CallsFixture {
    /// The calls.
    fn calls(&self) -> &dyn Calls;
    /// A tool of a table that does not belong to this command code.
    fn unknown(&self) -> ToolSpec;
}

pub mod rows {
    //! The ids of the rows of [`CallsSuite`](super::CallsSuite).
    use fs_conformance::RuleId;
    /// A tool without a command starts nothing and writes nothing.
    pub const UNKNOWN: RuleId = RuleId::new("calls.unknown-tool-is-none");
}
use rows::UNKNOWN;

/// Counts what is written.
#[derive(Default)]
struct Written(usize);

impl Output for Written {
    fn begin_struct(&mut self, _: &str, _: &str) {
        self.0 += 1;
    }
    fn begin_list(&mut self, _: &str, _: &str) {
        self.0 += 1;
    }
    fn field(&mut self, _: &str, _: Value<'_>) {
        self.0 += 1;
    }
    fn end(&mut self) {
        self.0 += 1;
    }
}

fn unknown<F: CallsFixture>(f: &mut F) -> Checked {
    let tool = f.unknown();
    let mut input = JsonInput::new(serde_json::json!({}));
    let mut output = Written::default();
    let started = f
        .calls()
        .call(&tool, &Connection::keyless(), &mut input, &mut output)
        .is_some();
    hold(!started, "a call is started for a tool without a command")?;
    hold(output.0 == 0, "something was written for that tool")
}

row!(Unknown, CallsFixture, UNKNOWN, unknown);

/// The rows of [`rows`], for all calls.
#[derive(Clone, Copy, Debug)]
pub struct CallsSuite;

impl<F: CallsFixture> Suite<F> for CallsSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("calls")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![Box::new(Unknown)]
    }
}
