//! The three kits over the real objects of this crate where they exist, and over fakes; every row is proven to fail on
//! a deliberately wrong one.
//! Pattern: Fake (test double) with switchable faults (the mutants).

use capnp_compiler::cligen::rt::{Input, Outcome, Output};
use capnp_compiler::mcpgen::rt::ToolSpec;
use fs_conformance::{Applied, Mutant, MutantId, Options, RuleId, Suite, prove, run};
use fs_mcp::conformance::{
    CallsFixture, CallsSuite, GrantsFixture, GrantsSuite, Release, RiskCase, RiskFixture,
    RiskSuite, calls_rows as c, grants_rows as g, risk_rows as r,
};
use fs_mcp::serve::calls::Call;
use fs_mcp::serve::{Calls, Connection, ConnectionKey, DenyAll, Grants, Recipient, TasksCalls};
use fs_mcp::{Mark, MarkFiles, RiskSource, Target, ToolRelease};
use futures::executor::block_on;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    None,
    AllowsStrangers,
    AnyTool,
    AnyPath,
    KeepsRevoked,
    MarksEverything,
    ReleasesEverything,
    EmptyReason,
    HidesReleases,
    AnswersAnyTool,
}

struct Store {
    fault: Fault,
    released: bool,
}

fn release() -> Release {
    Release {
        who: Recipient::of_key(&ConnectionKey::verified("bot")),
        tool: "diary.read".into(),
        path: "entries.line".into(),
    }
}

impl Grants for Store {
    fn allows(&self, who: &Recipient, tool: &str, path: &str) -> bool {
        let r = release();
        (self.released || self.fault == Fault::KeepsRevoked)
            && (*who == r.who || self.fault == Fault::AllowsStrangers)
            && (tool == r.tool || self.fault == Fault::AnyTool)
            && (path == r.path || self.fault == Fault::AnyPath)
    }
}

impl GrantsFixture for Store {
    fn grants(&self) -> &dyn Grants {
        self
    }
    fn release(&self) -> Option<Release> {
        Some(release())
    }
    fn revoke(&mut self) {
        self.released = false;
    }
}

fn store() -> Store {
    Store {
        fault: Fault::None,
        released: true,
    }
}

struct Nobody(DenyAll);

impl GrantsFixture for Nobody {
    fn grants(&self) -> &dyn Grants {
        &self.0
    }
    fn release(&self) -> Option<Release> {
        None
    }
    fn revoke(&mut self) {}
}

const MARKS: &str = r#"
[Draft]
send = { risk = "acts-in-name", capability = "message.send" }
[release]
"Reaction.key" = "a reaction key, not key material"
"#;

fn risk_case() -> RiskCase {
    RiskCase {
        written: vec![
            Target::item("messenger", "Draft", "send"),
            Target::item("messenger", "Reaction", "key"),
        ],
        neighbours: vec![
            Target::owner("messenger", "Draft"),
            Target::item("messenger", "Draft", "discard"),
            Target::item("messenger", "Reaction", "secret"),
        ],
    }
}

/// The real mark files, with a fault laid over them.
struct Marks {
    fault: Fault,
    files: MarkFiles,
    case: RiskCase,
}

fn marks() -> Marks {
    Marks {
        fault: Fault::None,
        files: MarkFiles::from_sources(&[("messenger", MARKS)]).unwrap(),
        case: risk_case(),
    }
}

impl RiskSource for Marks {
    fn mark(&self, target: &Target) -> Option<Mark> {
        let any = || self.files.mark(&self.case.written[0]);
        if self.fault == Fault::MarksEverything {
            return self.files.mark(target).or_else(any);
        }
        self.files.mark(target)
    }
    fn release(&self, target: &Target) -> Option<String> {
        if self.fault == Fault::ReleasesEverything {
            return Some("why not".into());
        }
        let found = self.files.release(target);
        if self.fault == Fault::EmptyReason {
            return found.map(|_| " ".into());
        }
        found
    }
    fn format(&self, target: &Target) -> Option<String> {
        self.files.format(target)
    }
    fn tool_release(&self, target: &Target) -> Option<ToolRelease> {
        self.files.tool_release(target)
    }
    fn targets(&self) -> Vec<Target> {
        let mut all = self.files.targets();
        if self.fault == Fault::HidesReleases {
            all.retain(|t| self.files.release(t).is_none());
        }
        all
    }
}

impl RiskFixture for Marks {
    fn source(&self) -> &dyn RiskSource {
        self
    }
    fn case(&self) -> &RiskCase {
        &self.case
    }
}

fn unknown_tool() -> ToolSpec {
    ToolSpec {
        name: "kit.nothing",
        title: "nothing",
        description: "a tool of another table",
        key: "kit/Kit.nothing",
        member: None,
        words: &["kit-no-such-word"],
        input_schema: r#"{"type":"object"}"#,
        output_schema: r#"{"type":"object"}"#,
        meta: "{}",
        risk: None,
        free_content: false,
    }
}

/// A fake with an empty command code.
struct NoCommands {
    fault: Fault,
}

impl Calls for NoCommands {
    fn call<'a>(
        &'a self,
        _tool: &ToolSpec,
        _who: &Connection,
        _input: &'a mut dyn Input,
        _output: &'a mut dyn Output,
    ) -> Option<Call<'a>> {
        (self.fault == Fault::AnswersAnyTool)
            .then(|| Box::pin(async { Ok(Outcome::none()) }) as Call<'a>)
    }
}

impl CallsFixture for NoCommands {
    fn calls(&self) -> &dyn Calls {
        self
    }
    fn unknown(&self) -> ToolSpec {
        unknown_tool()
    }
}

/// The real commands of `tasks.capnp`, against a client that leads nowhere.
struct Tasks(TasksCalls);

impl CallsFixture for Tasks {
    fn calls(&self) -> &dyn Calls {
        &self.0
    }
    fn unknown(&self) -> ToolSpec {
        unknown_tool()
    }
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
mutant_of!(Store);
mutant_of!(Marks);
mutant_of!(NoCommands);

/// The right object conforms, and every row is caught by one of the wrong ones.
fn proven<F: 'static>(suite: &dyn Suite<F>, fresh: fn() -> F, wrong: Vec<Wrong>)
where
    Wrong: Mutant<F>,
{
    let report = block_on(run(suite, &mut fresh(), &Options::default()));
    assert!(
        report.is_conformant() && report.skipped.is_empty(),
        "{report:?}"
    );
    let mutants: Vec<Box<dyn Mutant<F>>> = wrong
        .into_iter()
        .map(|w| Box::new(w) as Box<dyn Mutant<F>>)
        .collect();
    let proof = block_on(prove(
        suite,
        &move || Box::new(fresh()),
        &mutants,
        &Options::default(),
    ));
    assert!(proof.is_proven(), "{proof:?}");
}

#[test]
fn the_grants_kit() {
    proven(
        &GrantsSuite,
        store,
        vec![
            Wrong("allows-strangers", Fault::AllowsStrangers, g::STRANGER),
            Wrong("any-tool", Fault::AnyTool, g::OTHER_TOOL),
            Wrong("any-path", Fault::AnyPath, g::OTHER_PATH),
            Wrong("keeps-revoked", Fault::KeepsRevoked, g::REVOKED),
        ],
    );
    // The default of the crate releases nothing: one row runs, the others are listed as skipped.
    let options = Options {
        partial: true,
        ..Options::default()
    };
    let report = block_on(run(&GrantsSuite, &mut Nobody(DenyAll), &options));
    assert!(report.is_conformant(), "{report:?}");
    assert_eq!((report.checked, report.skipped.len()), (1, 3));
}

#[test]
fn the_risk_kit_over_the_mark_files() {
    proven(
        &RiskSuite,
        marks,
        vec![
            Wrong("marks-everything", Fault::MarksEverything, r::NO_MARK),
            Wrong("releases-all", Fault::ReleasesEverything, r::NO_RELEASE),
            Wrong("empty-reason", Fault::EmptyReason, r::REASONED),
            Wrong("hides-releases", Fault::HidesReleases, r::LISTED),
        ],
    );
}

#[test]
fn the_calls_kit() {
    proven(
        &CallsSuite,
        || NoCommands { fault: Fault::None },
        vec![Wrong("answers-any", Fault::AnswersAnyTool, c::UNKNOWN)],
    );
    let nowhere = capnp_rpc::new_future_client(async {
        Err::<fs_interfaces::tasks_capnp::tasks::Client, _>(capnp::Error::failed("nowhere".into()))
    });
    let report = block_on(run(
        &CallsSuite,
        &mut Tasks(TasksCalls(nowhere)),
        &Options::default(),
    ));
    assert!(report.is_conformant(), "{report:?}");
}
