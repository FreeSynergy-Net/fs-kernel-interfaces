//! The commands of the build tools.
//!
//! Pattern: Strategy – [`BuildCalls`] is the [`Calls`] of the build module; a tool is found by name AND words of the
//! table, the seat is a [`BotSeat`] (never a person in person), and what the seat may do is its [`Permit`].

use std::path::Path;
use std::time::Duration;

use capnp_compiler::cligen::rt::{CallError, ErrorKind, Input, Outcome, Output, Value};
use capnp_compiler::mcpgen::rt::ToolSpec;

use super::{BUILD_TOOLS, BuildPort, Permit, RunSummary};
use crate::serve::access::Connection;
use crate::serve::calls::{Call, Calls};
use crate::serve::refused::Refused;
use crate::serve::seat::BotSeat;

/// The build tools over a port.
pub struct BuildCalls<P> {
    port: P,
    permit: Permit,
}

impl<P: BuildPort> BuildCalls<P> {
    /// The tools over `port`, for the seat `_seat` (the proof that the connection is a bot or AI seat) with its permit.
    #[must_use]
    pub const fn new(port: P, permit: Permit, _seat: BotSeat) -> Self {
        Self { port, permit }
    }
}

fn bad(path: &str, why: &str) -> CallError {
    CallError {
        kind: ErrorKind::BadValue(why.to_owned()),
        path: path.to_owned(),
    }
}

fn say_summary(out: &mut dyn Output, s: &RunSummary) {
    out.field("run", Value::Text(&s.run));
    out.field("state", Value::Text(&s.state));
    out.field("what", Value::Text(&s.what));
    out.field("repo", Value::Text(&s.repo));
    out.field("askedBy", Value::Text(&s.asked_by));
    out.field("errors", Value::Uint(s.errors));
    out.field("warnings", Value::Uint(s.warnings));
}

impl<P: BuildPort> Calls for BuildCalls<P> {
    fn call<'a>(
        &'a self,
        tool: &ToolSpec,
        _who: &Connection,
        input: &'a mut dyn Input,
        output: &'a mut dyn Output,
    ) -> Result<Call<'a>, Refused> {
        // The tool is an entry of the table as a whole (name AND words), and the seat's permit lists it.
        let listed = BUILD_TOOLS
            .iter()
            .find(|t| t.name == tool.name && t.words == tool.words)
            .ok_or(Refused::Undeclared)?;
        if !self.permit.allows_tool(listed.name) {
            return Err(Refused::Undeclared);
        }
        // Who asked is the seat (its profile name), never the key of the connection: the key must not land in a run object.
        let asked_by = self.permit.name.clone();
        Ok(Box::pin(async move {
            match listed.name {
                "build.run" => self.run(&asked_by, input, output),
                "build.result" => self.result(input, output),
                _ => self.list(output),
            }
        }))
    }
}

impl<P: BuildPort> BuildCalls<P> {
    fn run(
        &self,
        asked_by: &str,
        input: &mut dyn Input,
        output: &mut dyn Output,
    ) -> Result<Outcome, CallError> {
        let repo = input
            .text("repo")?
            .ok_or_else(|| bad("repo", "the repo folder is required"))?;
        let what = input
            .text("what")?
            .ok_or_else(|| bad("what", "the kind of run is required"))?;
        if !self.permit.allows_what(&what) {
            return Err(bad("what", "this seat may not ask for that kind of run"));
        }
        // Canonical first (no symlink or `..` walks out of the folder), then checked against the PERMIT root; the
        // build module's own settings can only narrow that, never widen it.
        let canonical = Path::new(&repo)
            .canonicalize()
            .map_err(|_| bad("repo", "the repo folder does not exist"))?;
        if !self.permit.allows_repo(&canonical) {
            return Err(bad(
                "repo",
                "the repo is outside the folder this seat may build",
            ));
        }
        let repo = canonical.to_string_lossy().into_owned();
        let mut packages = Vec::new();
        for i in 0..input.count("packages")?.unwrap_or(0) {
            packages.push(
                input
                    .text(&format!("packages.{i}"))?
                    .ok_or_else(|| bad("packages", "a package name is missing"))?,
            );
        }
        let priority = input
            .int("priority")?
            .map_or(5, |p| u8::try_from(p.clamp(0, 9)).unwrap_or(5));
        let summary = self
            .port
            .ask(&repo, &what, &packages, asked_by, priority)
            .map_err(|e| bad("", &e.to_string()))?;
        output.begin_struct("", "RunAsked");
        output.field("run", Value::Text(&summary.run));
        output.field("state", Value::Text(&summary.state));
        output.end();
        Ok(Outcome::none())
    }

    fn result(&self, input: &mut dyn Input, output: &mut dyn Output) -> Result<Outcome, CallError> {
        let run = input
            .text("run")?
            .ok_or_else(|| bad("run", "the run id is required"))?;
        let limit = self.permit.result_wait_seconds;
        let wait = input
            .int("waitSeconds")?
            .map_or(limit, |w| u64::try_from(w.max(0)).unwrap_or(0).min(limit));
        let report = self
            .port
            .result(&run, Duration::from_secs(wait))
            .map_err(|e| bad("run", &e.to_string()))?;
        output.begin_struct("", "RunResult");
        output.field("run", Value::Text(&report.summary.run));
        output.field("state", Value::Text(&report.summary.state));
        output.field("over", Value::Bool(report.over));
        output.field("errors", Value::Uint(report.summary.errors));
        output.field("warnings", Value::Uint(report.summary.warnings));
        output.field("answer", Value::Text(&report.answer));
        output.end();
        Ok(Outcome::none())
    }

    fn list(&self, output: &mut dyn Output) -> Result<Outcome, CallError> {
        let runs = self.port.list().map_err(|e| bad("", &e.to_string()))?;
        output.begin_struct("", "RunList");
        output.begin_list("runs", "Run");
        for s in &runs {
            output.begin_struct("", "Run");
            say_summary(output, s);
            output.end();
        }
        output.end();
        output.end();
        Ok(Outcome::none())
    }
}
