//! A fake module "only the owner may change" (feature `fake`): proves the contract can be implemented and gives the wrapper tests a subject.
//!
//! Pattern: Strategy (test variant of [`RightsRules`]) in a Template Method subject ([`ModuleRead`] + [`ModuleCore`]). Deviation: the fake keeps its
//! records in memory and writes no change log; it counts the calls of `apply` so a test can show that a refused call never got there.

#![allow(clippy::unused_async_trait_impl, clippy::unnecessary_literal_bound)] // the fake has nothing to await; the trait is async

use crate::module::kinds;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use fs_kernel_types::{PersonRef, Utc};

use super::{
    Allowed, Applied, Ask, Blob, ChangeFeed, ChangePage, ChangesQuery, ClearedRevert, CommandFacts,
    Context, Declaration, Denied, HiddenReason, ModuleCore, ModuleRead, Page, PageQuery,
    RecordView, Refusal, RevisionToken, RightsRules, StepRef, Value, Verdict,
};
use crate::object::{CheckedName, CommandKey, KindName, Stamped};
use fs_kernel_decision::{Decide, Ruling};

type Owners = Arc<Mutex<HashMap<String, PersonRef>>>;

/// The command that makes a record; the maker is its owner.
pub const CREATE: &str = "note.create";
/// The command that changes a record; only its owner may run it.
pub const SET: &str = "note.set";
/// The kind of object the fake keeps.
pub const KIND: &str = "Note";

/// [`KIND`] as the object.
fn kind() -> KindName {
    KindName::parse(KIND).expect("the kind of the fake has the form of a kind name")
}

/// [`CREATE`] or [`SET`] as the object.
fn key(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("the keys of the fake have the form of a command key")
}

/// The rules: a create is free, every other command only for the owner of the record.
#[derive(Clone, Debug, Default)]
pub struct OwnerOnly {
    owners: Owners,
}

/// Why a non-owner may not change a record.
const NOT_OWNER: Denied = Denied::fixed("not-owner");
/// Why nobody may change a record that is not there.
const UNKNOWN_RECORD: Denied = Denied::fixed("unknown-record");

impl OwnerOnly {
    /// The same rules with `record` owned by `owner` (for a test of the rules alone, without the module that makes records).
    ///
    /// # Panics
    /// The table of owners is poisoned.
    #[must_use]
    pub fn owning(self, record: &str, owner: PersonRef) -> Self {
        self.owners
            .lock()
            .expect("owners")
            .insert(record.into(), owner);
        self
    }
}

impl Decide<Ask<'_>> for OwnerOnly {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'_>) -> Verdict {
        if ask.command == CREATE {
            return Ruling::Yes(Allowed::new());
        }
        let owners = self.owners.lock().expect("owners");
        match ask.record.and_then(|r| owners.get(r)) {
            Some(owner) if owner == ask.who.person() => Ruling::Yes(Allowed::new()),
            Some(_) => Ruling::No(NOT_OWNER),
            None => Ruling::No(UNKNOWN_RECORD),
        }
    }
}

impl RightsRules for OwnerOnly {
    fn hidden(&self, _who: &Context, _record: &str, _field: &str) -> Option<HiddenReason> {
        None
    }
}

/// The fake module: records `id -> text`, owners in a table shared with its rules.
#[derive(Debug)]
pub struct OwnerOnlyModule {
    rules: OwnerOnly,
    declared: Declaration,
    texts: Mutex<HashMap<String, String>>,
    revisions: Mutex<HashMap<String, u64>>,
    applied: AtomicUsize,
}

impl OwnerOnlyModule {
    /// An empty module that declares [`CREATE`] and [`SET`].
    ///
    /// # Panics
    /// Never: the two commands of the fake are a complete declaration.
    #[must_use]
    pub fn new() -> Self {
        let declared = Declaration::of(vec![
            CommandFacts::new(key(CREATE), kind(), "Create"),
            CommandFacts::new(key(SET), kind(), "Update"),
        ])
        .expect("the declaration of the fake");
        Self {
            rules: OwnerOnly::default(),
            declared,
            texts: Mutex::default(),
            revisions: Mutex::default(),
            applied: AtomicUsize::new(0),
        }
    }

    /// How often `apply` ran: a call the rules refused never counts.
    #[must_use]
    pub fn applied(&self) -> usize {
        self.applied.load(Ordering::SeqCst)
    }
}

impl Default for OwnerOnlyModule {
    fn default() -> Self {
        Self::new()
    }
}

impl ModuleRead for OwnerOnlyModule {
    fn level(&self) -> u32 {
        2
    }

    fn provider(&self) -> &str {
        "net.freesynergy.fake.owner-only"
    }

    fn rules(&self) -> &dyn RightsRules {
        &self.rules
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(&self, _cx: &Context, query: PageQuery) -> Result<Page, Refusal> {
        if query.filter.is_some() {
            return Err(Refusal::saying(
                &kinds::UNSUPPORTED,
                "this fake cannot filter",
            ));
        }
        let texts = self.texts.lock().expect("texts");
        let revisions = self.revisions.lock().expect("revisions");
        let mut records: Vec<RecordView> = texts
            .iter()
            .map(|(id, text)| RecordView {
                id: id.clone(),
                values: vec![Value::new("text", text)],
                revision: revisions
                    .get(id)
                    .and_then(|n| RevisionToken::from_wire_text(&n.to_string())),
                kind: Some(kind()),
                ..RecordView::default()
            })
            .collect();
        records.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Page {
            total: Some(records.len() as u64),
            records,
            ..Page::default()
        })
    }

    async fn blob(&self, _cx: &Context, _record: &str, _field: &str) -> Result<Blob, Refusal> {
        Err(Refusal::saying(&kinds::UNSUPPORTED, ""))
    }

    async fn changes(&self, _cx: &Context, _query: ChangesQuery) -> Result<ChangePage, Refusal> {
        Ok(ChangePage::default())
    }

    fn feed(&self, _sink: ChangeFeed) {}
}

impl ModuleCore for OwnerOnlyModule {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal> {
        self.applied.fetch_add(1, Ordering::SeqCst);
        let (cx, command) = (sent.who(), &sent.command().what);
        let text = command
            .args
            .iter()
            .find(|v| v.path == "text")
            .map(|v| v.text.clone())
            .unwrap_or_default();
        let id = match command.command.as_str() {
            CREATE => {
                let id = format!("note-{}", self.texts.lock().expect("texts").len() + 1);
                self.rules
                    .owners
                    .lock()
                    .expect("owners")
                    .insert(id.clone(), cx.person().clone());
                id
            }
            SET => command
                .record
                .clone()
                .ok_or_else(|| Refusal::saying(&kinds::BAD_ARGUMENTS, ""))?,
            _ => {
                return Err(Refusal::saying(&kinds::UNKNOWN_COMMAND, ""));
            }
        };
        self.texts.lock().expect("texts").insert(id.clone(), text);
        *self
            .revisions
            .lock()
            .expect("revisions")
            .entry(id.clone())
            .or_insert(0) += 1;
        Ok(Applied {
            record: id,
            ..Applied::default()
        })
    }

    async fn revert(
        &self,
        _cleared: ClearedRevert<'_>,
        _step: StepRef,
        _at: Utc,
    ) -> Result<Applied, Refusal> {
        Err(Refusal::saying(&kinds::NOT_REVERTIBLE, ""))
    }

    /// The fake writes no change log, so it can name no command.
    async fn command_of(&self, _cx: &Context, _change: &str) -> Result<Option<String>, Refusal> {
        Ok(None)
    }
}
