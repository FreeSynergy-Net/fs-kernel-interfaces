//! `FormSourceFixture`: what a service under test tells the suite (its client, its declared forms and commands, valid calls).
//!
//! Pattern: Template Method (the rules are fixed, the fixture supplies client, declared forms and valid calls).
//!
//! Behind the cargo feature `conformance`. It follows the ROWS, not semver: a new row is meant to break every fixture.

use crate::declared::DeclaredCommand;
use crate::fixture_values::{BlobSample, DeclaredForm, LaneCase, Ordered, Sample, ValueField};
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::object::ConditionSpec;

/// Pattern: Template Method – die Regeln der Suite stehen fest, die Fixture liefert nur Client, erklärte Formen und gültige Beispielaufrufe.
pub trait FormSourceFixture {
    /// The service under test.
    fn client(&self) -> form_source::Client;

    /// The level the service speaks (`hello`). Level 1 = the rules L2-* are skipped, never passed; from 2 they run.
    fn level(&self) -> u32 {
        1
    }

    /// A second connection to the SAME module: it stands for another program (`None` = rules L2-8 and L2-11 skipped).
    fn second(&self) -> Option<form_source::Client> {
        None
    }

    /// Whether the service can black out a change (`false` = the rule "gone" of L2-9 is skipped).
    fn can_redact(&self) -> bool {
        false
    }

    /// The `provider` the service must say in `hello` (`None` = any non-empty text).
    fn provider(&self) -> Option<&str> {
        None
    }

    /// The forms the module declares (`forms.json`): key, scope to read, its fields.
    fn forms(&self) -> Vec<DeclaredForm>;

    /// Whether `page` reads `type` (the source's type) and echoes the type that answered (row T4). `true` needs a declared
    /// form with a type (row T0); the read and rights rows then run on every typed entry. `false` (a module of before) = row T3 is reported as skipped, and
    /// [`forms`](FormSourceFixture::forms) must not name one form for two types (row T0).
    fn reads_source_type(&self) -> bool {
        false
    }

    /// The commands the module declares (`commands.json`).
    fn commands(&self) -> Vec<DeclaredCommand>;

    /// The kinds of the module and the function sets they joined (`"kinds"` of `commands.json`, [`crate::ModuleCatalog`]). Empty = the module declares none yet; rule 23 is then reported as skipped, not as passed.
    fn kinds(&self) -> Vec<crate::DeclaredKind> {
        Vec::new()
    }

    /// One valid call per command the suite may run (they change data, in this order).
    fn samples(&self) -> Vec<Sample>;

    /// Whether `page` refuses a scope it does not know (`false` = that row skipped; `watch` and `changes` are always asked).
    fn strict_scope(&self) -> bool {
        false
    }

    /// A command and a record the asking person may NOT change (`None` = rule skipped).
    fn forbidden(&self) -> Option<(String, String)> {
        None
    }

    /// A command on the whole set that the asking person may NOT run (not in `RecordPage.may`; `None` = rule skipped).
    fn forbidden_set(&self) -> Option<String> {
        None
    }

    /// Whether some form has an image or file field (`false` = `blob` must say `form-source-unsupported`).
    fn has_blob(&self) -> bool {
        self.blob_sample().is_some()
    }

    /// Fields of art `time` as (form key, path): every value read must be an RFC 3339 `date-time` with an offset or `Z`, never a local time.
    fn time_fields(&self) -> Vec<(String, String)> {
        Vec::new()
    }

    /// A create without the optional `lane` (`None` = skipped); see [`LaneCase`].
    fn create_without_lane(&self) -> Option<LaneCase> {
        None
    }

    /// One image or file field with content (`None` = rule 20 skipped).
    fn blob_sample(&self) -> Option<BlobSample> {
        None
    }

    /// A move in an ordered set by neighbours (`None` = rule 21 skipped).
    fn ordered(&self) -> Option<Ordered> {
        None
    }

    /// Fields that carry a value in the form of a standard (colour, duration, priority ...): form key, path and the word of the check (empty = rule 22 skipped).
    fn value_fields(&self) -> Vec<ValueField> {
        Vec::new()
    }

    /// The module's own checks for standards the suite does not ship; they are added to the shipped ones and never replace one
    /// (a taken word fails rule 22).
    fn value_checks(&self) -> Vec<Box<dyn crate::ValueCheck>> {
        Vec::new()
    }

    /// The part "filter" (`where` on `page`, level 3): see [`FilterCase`]. `None` = rows W1-W10 are reported as skipped
    /// ("not declared"), never as passed; row W0 runs always. A module that says level 3 AND declares `filters` for a form must
    /// bring it.
    fn filter(&self) -> Option<FilterCase> {
        None
    }

    /// The part "undo of a people-only command" (level 2): see [`crate::PeopleOnlyCase`]. A level 2 module whose
    /// [`commands`](FormSourceFixture::commands) declare any `human_only` command MUST bring it: `None` then FAILS row
    /// HR1. Without such a command, `None` = rows HR1-HR6 are reported as skipped, never as passed.
    fn people_only_revert(&self) -> Option<crate::PeopleOnlyCase> {
        None
    }

    /// The part "tree cursor" (`TreeAsk.after`, level 3): see [`TreeCase`]. `None` = rows TC1-TC6 are reported as skipped.
    fn tree(&self) -> Option<crate::TreeCase> {
        None
    }

    /// The part "narrowToAi" (additive, level 3): see [`crate::NarrowCase`]. Opt-in: `None` = rows NA1-NA5 are reported as
    /// skipped, never as passed, so a service that does not support the method stays green.
    fn narrowing(&self) -> Option<crate::NarrowCase> {
        None
    }
}

/// What the rows W1-W10 need: more records than the service examines per call (set that maximum small for the test), the second
/// asker not given one field of one record and not allowed to see another record at all. The leaves are the fixture's own filter
/// leaves.
///
/// Pattern: Parameter Object - the data of one filter setup. Build it with [`FilterCase::new`]; the other fields are set by name.
#[derive(Clone)]
#[non_exhaustive]
pub struct FilterCase {
    /// The filterable form.
    pub form: String,
    /// The scope to read it with.
    pub scope: String,
    /// The second asker: sees `record`, but not its hidden field. The owner is [`FormSourceFixture::client`].
    pub asker: form_source::Client,
    /// The record with the field hidden from `asker`.
    pub record: String,
    /// "hidden field = its real value" (the owner gets `record` with it).
    pub secret_is: ConditionSpec,
    /// "hidden field = another value" (the owner does not get `record` with it).
    pub secret_not: ConditionSpec,
    /// A leaf on a field `asker` is given that answers `Yes` for `record`; it has at least one argument.
    pub visible_is: ConditionSpec,
    /// A condition that answers `Yes` for every record of the form, for the owner and for `asker`.
    pub always: ConditionSpec,
    /// A condition the owner's FIRST records do not match: its matches lie behind the maximum of examined records (W9).
    pub far: ConditionSpec,
    /// All records the owner gets with `far` (W9); at least one.
    pub far_records: Vec<String>,
    /// Conditions deeper or larger than the service allows (W8); at least one.
    pub beyond: Vec<ConditionSpec>,
    /// A rights or membership leaf the service has registered elsewhere, well formed (W10).
    pub borrowed: ConditionSpec,
    /// A form (key, scope) the service cannot filter (`None` = W6 skipped).
    pub unfilterable: Option<(String, String)>,
}

impl FilterCase {
    /// A case for `form` with the second asker and the record that has the hidden field; every condition is empty until set.
    #[must_use]
    pub fn new(form: &str, asker: form_source::Client, record: &str) -> Self {
        Self {
            form: form.into(),
            scope: String::new(),
            asker,
            record: record.into(),
            secret_is: ConditionSpec::default(),
            secret_not: ConditionSpec::default(),
            visible_is: ConditionSpec::default(),
            always: ConditionSpec::default(),
            far: ConditionSpec::default(),
            far_records: Vec::new(),
            beyond: Vec::new(),
            borrowed: ConditionSpec::default(),
            unfilterable: None,
        }
    }
}
