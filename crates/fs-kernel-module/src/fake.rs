//! `FakeSource`: a small, complete `FormSource` of level 2 (level 1 on request) with example data (a board with cards).
//!
//! Pattern: Fake Object (a small, complete source with example data; see the type).

use std::cell::RefCell;
use std::rc::Rc;

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::object::{CheckedName, CommandKey, KindKey};

use crate::declared::Access;
use crate::declared::{CommandKind, DeclaredCommand, Param};
use crate::fixture_values::{DeclaredForm, Sample, Verify};
use crate::sets::DeclaredKind;

/// How the fake behaves; every mode but `Strict` breaks one rule on purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mode {
    /// All rules hold.
    Strict,
    /// Breaks the error channel: a refusal at `invoke` is an RPC exception, not `failed = true` + `problem`.
    LaxErrors,
    /// Breaks the shape of a refusal: a foreign problem type, `title` = the kind (no human text), and a `result` left on a refused write.
    LaxShape,
    /// Level 2: ignores the step key: the same `step` at `invokeIf` or `revert` runs again (a second effect, a second change).
    IgnoreStep,
    /// Breaks the standard values: a colour like `#12`, a duration like `1h`, a priority of 10, a column limit of 0, a state word `done`, a zone `Mars/Olympus`, an assignee that is no IRI.
    LaxValues,
    /// Breaks the rule "only `assignee` repeats": a second value at `priority` of the same card (both values are right).
    LaxRepeat,
    /// Breaks rule 6 for `watch` and `changes`: an unknown scope is not refused, it is passed through (like the default of `ModuleRead::resolve_scope`).
    LaxScope,
    /// Breaks the rule "the undo of a people-only command is for people only": a bot connection takes such a change back.
    BotReverts,
    /// A bot connection takes NOTHING back, people-only or not: it looks as if the rule were kept (row HR0 turns red).
    BotNeverReverts,
}

/// The form the fake serves.
pub const FORM: &str = "cards-in-columns@1.0.0";
pub(crate) const LOCKED: &str = "c3";
/// A command on the whole set that the asking person may NOT run (it is not in `RecordPage.may`).
pub(crate) const SET_LOCKED: &str = "card.clear";
/// The kind of object the fake keeps (`object` of its commands).
pub(crate) const CARD: &str = "Card";
/// The bytes of the image the fake serves for card `c1`, field `image` (when built `with_blob`).
pub const IMAGE: &[u8] = b"\x89PNG-fake-image-bytes";

/// Pattern: Fake Object (Test Double) – ein vollständiger, kleiner `FormSource` nach allen Regeln von Level 1 und 2 (eigenes Mini-Log im Speicher); Modi brechen gezielt eine Regel.
pub struct FakeSource {
    pub(crate) mode: Mode,
    pub(crate) sh: Rc<crate::fake_l2::Shared>,
    pub(crate) who: RefCell<crate::fake_l2::Who>,
    pub(crate) level: u32,
    pub(crate) blob: bool,
    pub(crate) boards: usize,
    /// `Some` = this connection is a bot's (see `fake_seat`).
    pub(crate) bot: Option<Box<fs_kernel_interfaces::module::Context>>,
}

impl FakeSource {
    /// The fake with three cards (`c3` is locked: the asking person may not change it).
    #[must_use]
    pub fn new(mode: Mode) -> Self {
        Self {
            mode,
            sh: Rc::new(crate::fake_l2::Shared::new()),
            who: RefCell::default(),
            level: crate::fake_l2::OWN_LEVEL,
            blob: false,
            boards: 1,
            bot: None,
        }
    }

    /// The same fake, but saying `level` in `hello`. Below 2 it answers `invokeIf`, `revert`, `changes`, `introduce` and `watch` with `unimplemented`.
    #[must_use]
    pub fn with_level(mut self, level: u32) -> Self {
        self.level = level;
        self
    }

    /// Another connection to the SAME module (same cards and log, own `introduce`): it stands for another program.
    #[must_use]
    pub fn connection(&self) -> Self {
        Self {
            mode: self.mode,
            sh: Rc::clone(&self.sh),
            who: RefCell::default(),
            level: self.level,
            blob: self.blob,
            boards: self.boards,
            bot: None,
        }
    }

    /// The same fake, but with an image field (`image` of card `c1`): `blob` answers instead of `unsupported`.
    #[must_use]
    pub fn with_blob(mut self) -> Self {
        self.blob = true;
        self
    }

    /// The same fake with `n` boards (default 1). A create without `lane` is only done with exactly one board.
    #[must_use]
    pub fn with_boards(mut self, n: usize) -> Self {
        self.boards = n;
        self
    }

    /// One command, decided without any RPC: the record made or changed (empty for a delete) and a short text, or the refusal as a VALUE
    /// (kind, status, human text). A host shell turns the refusal into its own problem type; the fake needs no `fs-rpc` for that.
    ///
    /// # Errors
    /// The [`FakeRefusal`] the service gives for this call.
    pub fn try_invoke(
        &self,
        command: &str,
        record: &str,
        args: &[(String, String)],
    ) -> Result<(String, &'static str), FakeRefusal> {
        self.run(command, record, args)
    }

    /// A client of a new fake in this process.
    #[must_use]
    pub fn client(mode: Mode) -> form_source::Client {
        capnp_rpc::new_client(Self::new(mode))
    }

    /// The forms the fake declares.
    #[must_use]
    pub fn forms() -> Vec<DeclaredForm> {
        let mut cards = DeclaredForm::new(
            FORM,
            [
                "title",
                "column",
                "image",
                "due",
                "description",
                "color",
                "estimated",
                "column-limit",
                "priority",
                "state",
                "time-zone",
                "assignee",
            ],
        );
        cards.source_type = fs_kernel_interfaces::module::TargetType::parse(CARD);
        vec![cards]
    }

    /// The commands the fake declares.
    ///
    /// # Panics
    /// Never: the keys are constants of the form of a command key.
    #[must_use]
    pub fn commands() -> Vec<DeclaredCommand> {
        let p = |n: &str, r: bool| Param {
            name: n.into(),
            required: r,
            kind: None,
            ..Param::default()
        };
        // What the wrapper asks (`ModuleRead::declared`): every command is for a `Card` and names its AS2 activity.
        let c = |key: &str, kind, activity: &str, access, params| {
            let key = CommandKey::parse(key)
                .expect("the keys of the fake have the form of a command key");
            let mut command = DeclaredCommand::new(key, kind);
            command.params = params;
            command.access = access;
            command.object = Some(CARD.into());
            command.activity = Some(activity.into());
            command
        };
        let (write, delete) = (Some(Access::Write), Some(Access::Delete));
        vec![
            c(
                "card.move",
                CommandKind::Record,
                "Move",
                write.clone(),
                vec![p("column", true), p("after", false), p("before", false)],
            ),
            c(SET_LOCKED, CommandKind::Set, "Delete", None, vec![]),
            c("card.delete", CommandKind::Record, "Delete", delete, vec![]),
            c(
                "card.create",
                CommandKind::Set,
                "Create",
                write,
                vec![p("title", true), p("column", true), p("lane", false)],
            ),
        ]
    }

    /// The kind of the fake and the function sets it joined: `card` moves (`ordering`) and is a record (`records`), with
    /// what the fake does not offer declared away - offer or declare away, rule 23.
    ///
    /// # Panics
    /// Never: the key is a constant of the form of a kind key.
    #[must_use]
    pub fn kinds() -> Vec<DeclaredKind> {
        let key = KindKey::parse("card").expect("the kind of the fake has the form of a kind key");
        let mut card = DeclaredKind::new(key)
            .with_set("ordering", 1)
            .with_set("records", 1);
        for word in ["update", "get", "list", "search"] {
            card = card.without(word, format!("card.absent.{word}"));
        }
        vec![card]
    }

    /// Valid calls on the fake, in an order that works.
    #[must_use]
    pub fn samples() -> Vec<Sample> {
        let a = |k: &str, v: &str| (k.to_owned(), v.to_owned());
        let mut moved = Sample::new("card.move", "c1");
        moved.args = vec![a("column", "done")];
        moved.makes_record = true;
        moved.verify = Verify::Value {
            form: FORM.into(),
            record: None,
            path: "column".into(),
            text: "done".into(),
        };
        let mut made = Sample::new("card.create", "");
        made.args = vec![a("title", "Made"), a("column", "todo"), a("lane", "main")];
        made.makes_record = true;
        made.verify = Verify::Value {
            form: FORM.into(),
            record: None,
            path: "title".into(),
            text: "Made".into(),
        };
        let mut deleted = Sample::new("card.delete", "c2");
        deleted.verify = Verify::Gone {
            form: FORM.into(),
            record: "c2".into(),
        };
        vec![moved, made, deleted]
    }

    pub(crate) fn kind_of(command: &str) -> Option<CommandKind> {
        Self::commands()
            .iter()
            .find(|c| c.key.as_str() == command)
            .map(|c| c.kind)
    }
}

pub(crate) fn refuse(kind: &str, status: u16, detail: &str) -> FakeRefusal {
    let title = match kind {
        "unknown-form" => "This form is not known",
        "unknown-scope" => "This scope is not known",
        "unknown-command" => "This command is not known",
        "unknown-record" => "This record is not known",
        "forbidden" => "You may not do this",
        "bad-arguments" => "The arguments are not right",
        "unsupported" => "This is not supported",
        _ => "The service could not do this",
    };
    FakeRefusal {
        kind: format!("form-source-{kind}"),
        status,
        title: title.to_owned(),
        detail: detail.to_owned(),
    }
}

/// A refusal as a value: the problem kind (`form-source-<kind>`), the HTTP-like status, a short text for people and the detail.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FakeRefusal {
    /// `form-source-<kind>` (the problem type of the contract).
    pub kind: String,
    /// The status of the table in `formsource.capnp`.
    pub status: u16,
    /// A short text for people (RFC 9457 `title`), never the kind.
    pub title: String,
    /// What exactly was wrong.
    pub detail: String,
}

impl FakeRefusal {
    pub(crate) fn error(&self) -> capnp::Error {
        capnp::Error::failed(format!("{}: {} ({})", self.kind, self.detail, self.status))
    }
}
