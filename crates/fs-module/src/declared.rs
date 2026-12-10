//! The declarations a module makes in `catalog/commands.json`: commands, parameters, arts, access, and what the wrapper must know (object, activity, human-only, read word, import).
//!
//! Pattern: Value Object – each type is one plain declared fact (`DeclaredCommand`, `Param`, `Choice`, `ParamKind`, `Access`, `CommandKind`); re-exported from the crate root.
use crate::expect::Expect;
use crate::param_source::ParamSource;
use fs_interfaces::forms::Art;
use fs_interfaces::object::CommandKey;

/// On what a command works.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommandKind {
    /// On one record (listed in `RecordView.may`).
    #[default]
    Record,
    /// On the set (listed in `RecordPage.may`).
    Set,
}

/// The art of a parameter, as `commands.json` writes it (`"type"`): the one list of arts of `forms.txt` ([`fs_interfaces::forms::Art`]; `Art::allowed_basics()` gives the basic types that may fill it).
///
/// Pattern: Value Object – wraps the existing [`Art`] and adds one open case, so a new word in a module never breaks an old reader.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParamKind {
    /// A word of the art list.
    Art(Art),
    /// Any other word; kept as written, never refused.
    Other(String),
}

impl ParamKind {
    /// Reads the word of `"type"` through [`Art::parse`]; an unknown word becomes [`ParamKind::Other`].
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        Art::parse(word).map_or_else(|| Self::Other(word.to_owned()), Self::Art)
    }
}

/// One answer of a choice parameter: the value that goes to the command and the word id of its label.
///
/// Pattern: Value Object – one entry of `choices` in `commands.json` (same idea as `choices` of `fields-in-groups@1.0.0`, JSON Schema `enum`; here with a word for each value).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Choice {
    /// The text that goes to the command.
    pub value: String,
    /// The word id (MF2) of the label the dialog shows.
    pub label: String,
}

impl Choice {
    /// The answer `value`, shown under the word id `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

impl Param {
    /// Is this a carried value: read with the record, sent back unchanged, never drawn or asked (see [`Param::carried`])?
    #[must_use]
    pub fn is_carried(&self) -> bool {
        self.carried
    }

    /// A parameter with a name; optional, no art, nothing else declared.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    /// The same parameter, filled by the host from the scope `scope` (see [`Param::context`]).
    #[must_use]
    pub fn with_context(mut self, scope: impl Into<String>) -> Self {
        self.context = Some(scope.into());
        self
    }

    /// The same parameter, marked as carried (see [`Param::carried`]).
    #[must_use]
    pub fn carried(mut self) -> Self {
        self.carried = true;
        self
    }

    /// The same parameter, with its answers read from `source` (see [`Param::source`]).
    #[must_use]
    pub fn with_source(mut self, source: ParamSource) -> Self {
        self.source = Some(source);
        self
    }
}

/// One parameter of a command; `required` must be given.
///
/// Pattern: Value Object (+ Tolerant Reader in the reader) – one declared field of a command; `context` names the scope the host fills the value from, nearest standard HL7 FHIR SDC `launchContext` + `initialExpression` + `questionnaire-hidden`, deviation: a fixed expression ("the chosen record of this scope") instead of `FHIRPath`, and "hidden" follows from "filled" instead of being declared; `kind` is the art the dialog draws (`None` = the module did not say). The dialog fields `min`, `max`, `choices`, `group`, `label`, `hint`, `default`, `repeats` and `order` are optional and only appended; from outside the crate build it with `new(..)` and set the fields (the struct is `#[non_exhaustive]`, so a new field is never a break).
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct Param {
    /// The field name.
    pub name: String,
    /// Must be given.
    pub required: bool,
    /// The art of the field (`"type"` in `commands.json`); `None` when not declared.
    pub kind: Option<ParamKind>,
    /// The lowest allowed value (`min`, JSON Schema `minimum`, as in `forms.txt`): for a number art the value itself, for a text art the length in characters; `None` = no limit.
    pub min: Option<f64>,
    /// The highest allowed value (`max`, JSON Schema `maximum`): same meaning as `min`; `None` = no limit.
    pub max: Option<f64>,
    /// The answers to pick from (`choices`); empty = free input. The order is the order in the dialog.
    pub choices: Vec<Choice>,
    /// The word id (MF2) of the group title in the dialog; parameters with the same value form one group, the order of `params` is the order in the dialog.
    pub group: Option<String>,
    /// The word id (MF2) of the field's name in the dialog (`label`, the channel `label` of `fields-in-groups@1.0.0`, JSON Schema `title`, FHIR `item.text`); `None` = not declared, the host shows `name`.
    pub label: Option<String>,
    /// The word id (MF2) of the text of the field (`hint`); `None` when not declared.
    pub hint: Option<String>,
    /// The preset answers (`default`, JSON Schema `default`, as in `fields-in-groups@1.0.0`); empty = none. A list because a repeating field (`repeats`) may start with several values; a single text or number in the file is read as one value. Several values with `repeats = false`: the host decides (open); the reader keeps all.
    pub default: Vec<String>,
    /// The field takes several values (`repeats`, the rule "repeated value" of `single-record@1.2.0`: several e-mails, phones); each value goes to the command as its own argument of the same name. `false` when not declared.
    pub repeats: bool,
    /// The place of the field (`order`, the channel of `fields-in-groups@1.0.0`); `None` = not declared, then the order of `params` counts. A number, not a whole number: `forms.txt` says the place is never an integer (so a field can be put between two others); `3` and `1.5` both read.
    pub order: Option<f64>,
    /// The scope the host fills the value from (`context`): the name of a scope that a source of the same module carries (`"boards"`, `"calendars"`), the same word as the key in the host's page scope. When the host has the chosen record of that scope, it puts its key here and does not show the field; without a choice (or an unknown word) the field stays visible and `required` counts as declared. The module always checks the value itself (existence, rights); hidden is never a security border. `None` = not declared.
    pub context: Option<String>,
    /// Where the answers come from (`source`, a form of the same module plus a scope template with `{param}` of the same command, see [`ParamSource`]), e.g. the columns of the chosen board. A source that answers wins over static `choices`; without a value for a variable, an error or an empty list the field stays free input. `None` = not declared.
    pub source: Option<ParamSource>,
    /// `sees`: this parameter names an object of ANOTHER module that the caller must be able to see; the value is the name of the parameter of the same command that carries the KIND of that object (an id names no kind). The caller's router asks the owner of that kind for a proof of sight and attaches it (`fs_interfaces::object::Proof`); the module redeems it and refuses the command without one. Not `context` (that word fills a value from a scope). A reader that does not know `sees` attaches nothing, and the command is refused: fail closed.
    pub sees: Option<String>,
    /// `field`: the type field of the command's kind this parameter sets (`allDay` for the parameter `all-day`): the ONE declared mapping parameter -> stored fact. The host fills a dialog through the fact, never by comparing spellings; a parameter without `field` is filled by equal name. `None` = it sets nothing stored, or its name is the field's ([`crate::check_param_fields`] turns red where that is not true).
    pub field: Option<String>,
    /// DEPRECATED, kept until 0.7.0: revisions travel in `Invocation.expect` (declared by `DeclaredCommand::expect`) and `RecordView.revision`; removed in 0.7.0 if no module uses it.
    ///
    /// `carried`: the value is read by the host WITH the record (from `path`, the name of the value the module serves) and sent back unchanged as this argument of the command; it is never drawn and never asked by a dialog, and it has no `field`. The host knows neither its name nor its meaning (a revision token is the module's word). `false` when not declared = as before; the reader refuses `carried` together with `field`.
    pub carried: bool,
}

/// A declared command by its contract key (`card.move`, not the host id).
///
/// Pattern: Value Object (+ Tolerant Reader in the reader; deviation: `question` holds a message with one variable, `$name`, which the host fills when it asks) – what a module says about one command (key, on what, fields, title, question, access, revert, alternatives). The fields after `params` are optional and only appended; from outside the crate build it with `new(..)` and set the fields (the struct is `#[non_exhaustive]`, so a new field is never a break).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct DeclaredCommand {
    /// The contract key.
    pub key: CommandKey,
    /// The word id (MF2, e.g. `person.cmd.profile-create`) of the title for menu and dialog (`"label"` in `commands.json`); `None` when not declared.
    pub label: Option<String>,
    /// Record or set.
    pub kind: CommandKind,
    /// Its parameters.
    pub params: Vec<Param>,
    /// What the command does to the data (`"access"` in `commands.json`); `None` when not declared. [`Access::Delete`] is the destructive one for the host.
    pub access: Option<Access>,
    /// The key of the command that takes this one back (`"revert"`, e.g. `task.restore`); `None` = it cannot be taken back, so the host asks before it fires; with a key the host fires and offers "undo".
    pub revert: Option<CommandKey>,
    /// The word id (MF2) of the question the host asks before the command runs (`question`), only used when it asks (`access = delete` without `revert`, or `confirm` of the description). One variable: `$name` = the value that names the record (the host fills it); `None` = the host asks with its own words.
    pub question: Option<String>,
    /// Alternatives among the parameters (`"one_of"`: `[["record","id"]]`): from each inner list at least one name must be given. Those names are then not counted as required one by one. Empty = none.
    pub one_of: Vec<Vec<String>>,
    /// The kind of object the command is for (`"object"`: the name of its type description, `Person`); `None` when not declared. REQUIRED from contract 0.6.0 on: [`crate::declaration`] refuses a command without it.
    pub object: Option<String>,
    /// The AS2 activity type (`"activity"`: `Create`, `Update`, `Delete` ...); `None` when not declared. REQUIRED like `object`.
    pub activity: Option<String>,
    /// Only a person may send it (`"human_only"`); `false` when not declared. A word that is not a JSON flag is read as `true`: an unclear word closes.
    pub human_only: bool,
    /// The function word of the set `records.read` this command IS (`"reads"`: `get`, `list`, `search`); `None` = it is not a read word.
    pub reads: Option<String>,
    /// An imported file may ask for this command (`"import"`); `false` when not declared = never from a file. A value that is no JSON flag refuses the file.
    pub import: bool,
    /// Whether the caller must send the revision it saw (`"expect"`: `none`, `required`); [`Expect::None`] when not declared. Only a record command may say `required` ([`crate::declaration`] refuses it on a set command); the revision comes with the record (`RecordView.revision`) and goes back as `Invocation.expect`.
    pub expect: Expect,
}

impl DeclaredCommand {
    /// A command with a key and a kind and nothing else declared.
    #[must_use]
    pub fn new(key: CommandKey, kind: CommandKind) -> Self {
        Self {
            key,
            label: None,
            kind,
            params: Vec::new(),
            access: None,
            revert: None,
            question: None,
            one_of: Vec::new(),
            object: None,
            activity: None,
            human_only: false,
            reads: None,
            import: false,
            expect: Expect::None,
        }
    }
}

/// What a command does to the data, as `commands.json` writes it (`"access"`).
///
/// Pattern: Value Object – the closed words of the files (`read`, `write`, `delete`) plus one open case, so a new word never breaks an old reader (same shape as [`ParamKind`]).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Access {
    /// Only reads.
    Read,
    /// Creates or changes.
    Write,
    /// Removes; the host treats it as destructive.
    Delete,
    /// Any other word; kept as written, never refused.
    Other(String),
}

impl Access {
    /// Reads the word of `"access"`; an unknown word becomes [`Access::Other`].
    #[must_use]
    pub fn from_word(word: &str) -> Self {
        match word {
            "read" => Self::Read,
            "write" => Self::Write,
            "delete" => Self::Delete,
            other => Self::Other(other.to_owned()),
        }
    }
}
