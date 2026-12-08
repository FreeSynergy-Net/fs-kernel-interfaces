//! `FormSourceFixture`: what a service under test tells the suite (its client, its declared forms and commands, valid calls).
//!
//! Pattern: Template Method (the rules are fixed, the fixture supplies client, declared forms and valid calls).
//!
//! Behind the cargo feature `conformance`. It follows the ROWS, not semver: a new row is meant to break every fixture.

use crate::declared::DeclaredCommand;
use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::object::ConditionSpec;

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

    /// The commands the module declares (`commands.json`).
    fn commands(&self) -> Vec<DeclaredCommand>;

    /// The kinds of the module and the function sets they joined (`"kinds"` of `commands.json`, [`crate::read_kinds`]). Empty = the module declares none yet; rule 23 is then reported as skipped, not as passed.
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

    /// Fields that carry a value in the form of a standard (colour, duration, priority ...): form key, path and kind (empty = rule 22 skipped).
    fn value_fields(&self) -> Vec<ValueField> {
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
    /// HR1. Without such a command, `None` = rows HR1-HR3 are reported as skipped, never as passed.
    fn people_only_revert(&self) -> Option<crate::PeopleOnlyCase> {
        None
    }

    /// The part "tree cursor" (`TreeAsk.after`, level 3): see [`TreeCase`]. `None` = rows TC1-TC6 are reported as skipped.
    fn tree(&self) -> Option<crate::TreeCase> {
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

/// A field with bytes: the record and the field name for `blob`.
#[derive(Clone, Debug)]
pub struct BlobSample {
    /// The record.
    pub record: String,
    /// The field name.
    pub field: String,
}

/// A command that places a record by its neighbours: `args` are the other required arguments (for example the column).
#[derive(Clone, Debug)]
pub struct Ordered {
    /// The contract key of the move command.
    pub command: String,
    /// The form to read the order from.
    pub form: String,
    /// The record that moves.
    pub record: String,
    /// The record it is placed next to (it must exist and differ from `record`).
    pub neighbour: String,
    /// The other required arguments.
    pub args: Vec<(String, String)>,
}

/// A declared form: key `name@x.y.z`, the scope to read it with (empty = all) and the field names (dotted paths) its records may carry.
#[derive(Clone, Debug)]
pub struct DeclaredForm {
    /// `name@x.y.z`.
    pub key: String,
    /// The scope the suite reads with.
    pub scope: String,
    /// The field names of the module.
    pub fields: Vec<String>,
}

/// What a read must show after a sample ran.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum Verify {
    /// Nothing to read back.
    None,
    /// The record (`None` = the one named in `result.record`) carries `text` at `path` in the form `form`.
    Value {
        form: String,
        record: Option<String>,
        path: String,
        text: String,
    },
    /// The record is gone from the form.
    Gone { form: String, record: String },
}

/// One valid call and its effect.
#[derive(Clone, Debug)]
pub struct Sample {
    /// The contract key.
    pub command: String,
    /// The record (empty for a set command).
    pub record: String,
    /// The arguments by field name.
    pub args: Vec<(String, String)>,
    /// `true`: `result.record` must be set (not for a delete).
    pub makes_record: bool,
    /// The read-back.
    pub verify: Verify,
}

/// A create command called WITHOUT `lane`. Rule: exactly ONE board = that board (`accepted`); no or several boards = `bad-arguments` 400 with a
/// text for people, never a silent guess.
#[derive(Clone, Debug)]
pub struct LaneCase {
    /// The contract key of the create command.
    pub command: String,
    /// The arguments (no `lane`).
    pub args: Vec<(String, String)>,
    /// `true`: the service has exactly one board, the create is done. `false`: none or several, it is refused.
    pub accepted: bool,
}

/// What a value field carries; each kind names its standard (JSCalendar = RFC 8984).
///
/// Pattern: Strategy (each kind is one check of one standard; rule 22 picks it by the kind). Appended only: `#[non_exhaustive]`, so a match outside this crate needs a fail-closed wildcard arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueKind {
    /// Free text (`description`, RFC 8984 section 4.2.2): not empty.
    Description,
    /// `color` (RFC 8984 section 4.2.11): a CSS3 colour name or `#rgb` / `#rrggbb`.
    Color,
    /// `estimatedDuration` (RFC 8984 sections 5.2.3 and 1.4.6): an ISO 8601 duration such as `PT1H`.
    Estimated,
    /// The WIP limit of a column (no standard): a whole number of at least 1; no limit = no value.
    ColumnLimit,
    /// `priority` (RFC 8984 section 4.4.1): an integer 0 to 9.
    Priority,
    /// `progress` (RFC 8984 section 5.2.5): one of `needs-action`, `in-process`, `completed`, `failed`, `cancelled`, as written (lower case), or a vendor word `<domain>:<name>`.
    State,
    /// `timeZone` (RFC 8984 section 4.7.1): an IANA time zone name such as `Europe/Berlin`; no custom `/...` id.
    TimeZone,
    /// A person as reference (an IRI, RFC 3987: `scheme:rest`). The ONLY kind whose value may repeat at one card (one value per person).
    Assignee,
}

impl ValueKind {
    /// Whether one card may carry several values of this kind (only the assignee: one value per person).
    #[must_use]
    pub fn repeats(self) -> bool {
        matches!(self, Self::Assignee)
    }
}

/// One field with a value of a standard: the form, the path of the field and the kind.
#[derive(Clone, Debug)]
pub struct ValueField {
    /// `name@x.y.z`.
    pub form: String,
    /// The field name of the module.
    pub path: String,
    /// What it carries.
    pub kind: ValueKind,
}
