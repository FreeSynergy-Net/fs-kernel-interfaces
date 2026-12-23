//! The sample data the rules use: an actor, a run, a priced model, asks, and a catalog of commands.
//!
//! Pattern: Object Mother (one place for every sample). Nothing here is a constant of the contract: it is test data.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use fs_kernel_interfaces::module::{CommandFacts, RunMark};
use fs_kernel_interfaces::object::{Budget, ObjectRef, Permit};
use fs_kernel_types::describe::{CommandDescription, FieldDescription};
use fs_kernel_types::types_capnp::CommandKind;
use fs_kernel_types::{
    BasicRules, BasicType, BasicValue, CheckedName, CommandKey, KindName, Measure, PersonArt,
    PersonRef, Reference,
};

use super::fixture::{GateSetup, KitClock, kit_rules};
use crate::{
    AiActor, BudgetCaps, ModelEntry, ModelName, Price, ProviderKey, ProviderName, ToolCatalog,
    TurnAsk, TurnBudget, TurnId, Where,
};

/// A key of a command.
#[must_use]
pub fn key(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// A money amount in euro.
#[must_use]
pub fn euro(amount: &str) -> Measure {
    Measure::from_parts(amount, "iso4217:EUR").expect("euro")
}

/// A provider named `name` at `place`.
#[must_use]
pub fn provider(name: &str, place: Where) -> ProviderKey {
    ProviderKey::new(ProviderName::new(name).expect("name"), place)
}

/// The AI actor of the rows.
#[must_use]
pub fn actor() -> AiActor {
    AiActor::new(ObjectRef::new(KindName::parse("Ai").expect("kind"), "ai-1"))
}

/// The run of the rows.
#[must_use]
pub fn run() -> RunMark {
    let person = PersonRef {
        id: Reference::parse("urn:uuid:00000000-0000-4000-8000-000000000001").expect("reference"),
        art: PersonArt::Person,
        abzug: None,
    };
    RunMark::new(
        ObjectRef::new(KindName::parse("Run").expect("kind"), "run-1"),
        person,
    )
}

/// A model with a context of 1000 tokens, an output cap of 500 and a price in euro (input 0.000003, output 0.000015 a token).
#[must_use]
pub fn model(name: &str) -> ModelEntry {
    ModelEntry::new(ModelName::new(name).expect("model"), 1000, 500)
        .with_price(Price::new(euro("0.000003"), euro("0.000015")))
}

/// The budget of the rows: 200 output tokens, 2 tool calls, 60 seconds, 10 euro.
#[must_use]
pub fn budget() -> TurnBudget {
    let caps = BudgetCaps::none()
        .with_output_tokens(200)
        .with_tool_calls(2)
        .with_wall(Duration::from_secs(60))
        .with_money(euro("10"));
    TurnBudget::effective(&caps, &BudgetCaps::none(), &BudgetCaps::none()).expect("budget")
}

/// A budget like [`budget`] whose sources name NO money cap.
#[must_use]
pub fn budget_without_money() -> TurnBudget {
    let caps = BudgetCaps::none()
        .with_output_tokens(200)
        .with_tool_calls(2)
        .with_wall(Duration::from_secs(60));
    TurnBudget::effective(&caps, &BudgetCaps::none(), &BudgetCaps::none()).expect("budget")
}

/// An ask of `model` under `budget`.
#[must_use]
pub fn ask(model: ModelEntry, budget: TurnBudget) -> TurnAsk {
    TurnAsk::new(
        TurnId::new("turn-1").expect("turn"),
        actor(),
        run(),
        model,
        budget,
    )
    .with_input_estimate(100)
}

/// A fresh clock.
#[must_use]
pub fn clock() -> Arc<KitClock> {
    Arc::new(KitClock::default())
}

/// The commands of the gate rows.
pub struct KitCatalog {
    entries: BTreeMap<String, (CommandDescription, CommandFacts)>,
    rules: BasicRules,
}

impl KitCatalog {
    /// `files.read` (open, `path` required), `files.write` (human only), `build.run`, `mail.send`, `calendar.add`, `notes.add`
    /// (a whole `count` too), and `shell.run` (not for AI).
    ///
    /// # Panics
    /// Never: the sample names are valid.
    #[must_use]
    pub fn standard() -> Self {
        let mut entries = BTreeMap::new();
        let mut add =
            |name: &str, fields: Vec<FieldDescription>, facts: fn(CommandFacts) -> CommandFacts| {
                let mut description = CommandDescription::new(name, CommandKind::Change, "label");
                for field in fields {
                    description = description.input(field);
                }
                let base =
                    CommandFacts::new(key(name), KindName::parse("Note").expect("kind"), "Update");
                entries.insert(name.to_owned(), (description, facts(base)));
            };
        let path = || FieldDescription::new("path", BasicType::Text).required();
        add("files.read", vec![path()], |f| f);
        add("files.write", vec![path()], CommandFacts::for_people_only);
        add("build.run", vec![], |f| f);
        add("mail.send", vec![], |f| f);
        add("calendar.add", vec![], |f| f);
        add("shell.run", vec![], CommandFacts::not_for_ai);
        add(
            "notes.add",
            vec![
                FieldDescription::new("title", BasicType::Text).required(),
                FieldDescription::new("count", BasicType::Integer),
            ],
            |f| f,
        );
        Self {
            entries,
            rules: kit_rules(),
        }
    }
}

impl ToolCatalog for KitCatalog {
    fn describe(&self, key: &CommandKey) -> Option<&CommandDescription> {
        self.entries.get(key.as_str()).map(|e| &e.0)
    }

    fn facts(&self, key: &CommandKey) -> Option<&CommandFacts> {
        self.entries.get(key.as_str()).map(|e| &e.1)
    }

    fn rules(&self) -> &BasicRules {
        &self.rules
    }
}

/// The gate rows' setup: the permit lists every word but `build.run`; the actor lacks `mail.send`; the person did not allow
/// `calendar.add`.
/// # Panics
/// Never: the sample names are valid.
#[must_use]
pub fn gate_setup() -> GateSetup {
    let listed = [
        "files.read",
        "files.write",
        "mail.send",
        "calendar.add",
        "shell.run",
        "notes.add",
    ];
    let permit =
        Permit::of(listed.iter().map(|k| key(k)), Vec::new(), Budget::default()).expect("permit");
    let rights = [
        "files.read",
        "files.write",
        "calendar.add",
        "shell.run",
        "notes.add",
        "build.run",
    ];
    let allows = [
        "files.read",
        "files.write",
        "mail.send",
        "shell.run",
        "notes.add",
        "build.run",
    ];
    GateSetup {
        catalog: Arc::new(KitCatalog::standard()),
        permit,
        actor_rights: rights.iter().map(|k| key(k)).collect(),
        person_allows: allows.iter().map(|k| key(k)).collect(),
    }
}
