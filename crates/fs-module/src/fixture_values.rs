//! The plain values a [`crate::FormSourceFixture`] hands to the suite: forms, calls, cases and value fields.
//!
//! Pattern: Parameter Object - each type is the data of one setup of one row; what can grow is built with `new(..)`.
//!
//! Behind the cargo feature `conformance`. It follows the ROWS, not semver: a new row is meant to break every fixture.

/// A field with bytes: the record and the field name for `blob`. Closed: these two name a blob, no field is added.
#[derive(Clone, Debug)]
pub struct BlobSample {
    /// The record.
    pub record: String,
    /// The field name.
    pub field: String,
}

/// A command that places a record by its neighbours: `args` are the other required arguments (for example the column).
///
/// Pattern: Parameter Object - build it with [`Ordered::new`]; `args` is set by name.
#[derive(Clone, Debug)]
#[non_exhaustive]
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

impl Ordered {
    /// `command` places `record` next to `neighbour`, read in `form`; no other argument until set.
    #[must_use]
    pub fn new(command: &str, form: &str, record: &str, neighbour: &str) -> Self {
        Self {
            command: command.into(),
            form: form.into(),
            record: record.into(),
            neighbour: neighbour.into(),
            args: Vec::new(),
        }
    }
}

/// A declared form: key `name@x.y.z`, the type of its source, the scope to read it with (empty = all) and the field names (dotted paths) its records may carry.
///
/// Pattern: Parameter Object - build it with [`DeclaredForm::new`]; `scope` and `source_type` are set by name.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct DeclaredForm {
    /// `name@x.y.z`.
    pub key: String,
    /// The scope the suite reads with.
    pub scope: String,
    /// The field names of the module.
    pub fields: Vec<String>,
    /// The `type` of the entry in `forms.json` (the type of the source); `None` = not told, rows T skip it. Forms are
    /// listed in the order of the declaration: of two types under one form the first answers a caller that names none.
    pub source_type: Option<fs_kernel_interfaces::module::TargetType>,
}

impl DeclaredForm {
    /// The form `key` with its field names, read with the empty scope (all) until `scope` is set.
    #[must_use]
    pub fn new(key: &str, fields: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            key: key.into(),
            scope: String::new(),
            fields: fields.into_iter().map(Into::into).collect(),
            source_type: None,
        }
    }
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
///
/// Pattern: Parameter Object - build it with [`Sample::new`]; the other fields are set by name.
#[derive(Clone, Debug)]
#[non_exhaustive]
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

impl Sample {
    /// A call of `command` on `record` (empty for a set command): no argument, no new record, nothing read back until set.
    #[must_use]
    pub fn new(command: &str, record: &str) -> Self {
        Self {
            command: command.into(),
            record: record.into(),
            args: Vec::new(),
            makes_record: false,
            verify: Verify::None,
        }
    }
}

/// A create command called WITHOUT `lane`. Rule: exactly ONE board = that board (`accepted`); no or several boards = `bad-arguments` 400 with a
/// text for people, never a silent guess.
///
/// Pattern: Parameter Object - build it with [`LaneCase::new`]; `args` is set by name.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct LaneCase {
    /// The contract key of the create command.
    pub command: String,
    /// The arguments (no `lane`).
    pub args: Vec<(String, String)>,
    /// `true`: the service has exactly one board, the create is done. `false`: none or several, it is refused.
    pub accepted: bool,
}

impl LaneCase {
    /// `command` called without `lane`, done (`accepted`) or refused; no argument until set.
    #[must_use]
    pub fn new(command: &str, accepted: bool) -> Self {
        Self {
            command: command.into(),
            args: Vec::new(),
            accepted,
        }
    }
}

/// One field with a value of a standard: the form, the path of the field and the word of its check ([`crate::ValueCheck`]).
/// Shipped words, each with its standard (JSCalendar = RFC 8984): `description` (4.2.2), `color` (4.2.11), `estimated`
/// (`estimatedDuration`, 5.2.3), `column-limit` (no standard), `priority` (4.4.1), `state` (`progress`, 5.2.5), `time-zone`
/// (`timeZone`, 4.7.1), `assignee` (an IRI, RFC 3987; the only one that repeats at one card), `mark` (no standard: a key of a kind of actor).
///
/// Pattern: Parameter Object - build it with [`ValueField::new`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct ValueField {
    /// `name@x.y.z`.
    pub form: String,
    /// The field name of the module.
    pub path: String,
    /// The word of the check; one that no check answers to fails rule 22.
    pub check: String,
}

impl ValueField {
    /// The field `path` of `form`, checked by the check under the word `check`.
    #[must_use]
    pub fn new(form: &str, path: &str, check: &str) -> Self {
        Self {
            form: form.into(),
            path: path.into(),
            check: check.into(),
        }
    }
}
