//! `FakeCore`: the fake as a module (`ModuleRead` + `ModuleCore`, no capnp). The effect lives in the module, the right in `FakeRules`.
//!
//! Pattern: Fake Object (Test Double) as `ModuleCore`; deviation: it checks no rights, they are in `FakeRules` (a wrapper asks them), and it
//! keeps the last stamp it was handed, so a wrapper test can show WHAT the wrapper stamped (`last_sent`). It uses the same facts as `FakeSource` (`Shared`, `effect`, `rows`), so there is ONE body of the fake.

#![allow(clippy::unused_async_trait_impl, clippy::unnecessary_literal_bound)] // the fake has nothing to await; the trait is async
#![allow(clippy::result_large_err)] // `module::Refusal` is the error type of the contract `ModuleCore`

use std::sync::Mutex;

use fs_interfaces::module::{
    Applied, Blob, ChangeFeed, ChangePage, ChangesQuery, Context, Declaration, Follow, ModuleCore,
    ModuleRead, Page, PageQuery, RecordView, RightsRules, StepRef, Value,
};
use fs_interfaces::object::Stamped;
use fs_types::Utc;

use crate::declared::CommandKind;
use crate::fake::{FakeSource, Mode};
use crate::fake_core_ids::{change_ref, uuid_number};
use crate::fake_core_out::{outcome, refusal};
use crate::fake_l2::{Outcome, Who};
use crate::fake_rows::window;
use crate::fake_rules::{FakeRules, offered};

/// Pattern: Fake Object (Test Double) as `ModuleCore`; deviation: it prüft keine Rechte (they are in [`FakeRules`]), it only acts.
/// The same small board as [`FakeSource`] (same state, same modes), level 2, provider `fake`, without capnp.
pub struct FakeCore {
    pub(crate) src: FakeSource,
    rules: FakeRules,
    declared: Declaration,
    sent: Mutex<Option<Stamped>>,
}

impl FakeCore {
    /// The fake with three cards, `mode` as at [`FakeSource::new`] (a mode breaks one rule on purpose, `IgnoreStep` the step rule).
    /// It declares [`FakeSource::commands`].
    ///
    /// # Panics
    /// Never: the commands of the fake are a complete declaration.
    #[must_use]
    pub fn new(mode: Mode) -> Self {
        Self {
            src: FakeSource::new(mode),
            rules: FakeRules,
            declared: crate::declaration(&FakeSource::commands()).expect("the fake declares"),
            sent: Mutex::new(None),
        }
    }

    /// The same fake with `command` declared for people only (`human_only`): a bot or a run can neither send it nor take
    /// a change back that it made.
    ///
    /// # Panics
    /// Never: the commands of the fake stay a complete declaration.
    #[must_use]
    pub fn people_only(mut self, command: &str) -> Self {
        self.src.sh.set_people_only(command);
        let mut commands = FakeSource::commands();
        for c in &mut commands {
            c.human_only = self.src.sh.is_people_only(&c.key);
        }
        self.declared = crate::declaration(&commands).expect("the fake declares");
        self
    }

    /// The stamp of the last `apply`: who, when, kind, activity and trail as the wrapper made them. `None` = nothing came.
    #[must_use]
    pub fn last_sent(&self) -> Option<Stamped> {
        self.sent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// The same, with an image field (`image` of card `c1`).
    #[must_use]
    pub fn with_blob(mut self) -> Self {
        self.src = self.src.with_blob();
        self
    }

    /// The same, with `n` boards (default 1).
    #[must_use]
    pub fn with_boards(mut self, n: usize) -> Self {
        self.src = self.src.with_boards(n);
        self
    }
}

fn who_of(cx: &Context) -> Who {
    Who {
        program: cx.claimed().program.clone(),
        instance: cx.claimed().instance.clone(),
        device: cx.claimed().device.clone(),
    }
}

impl ModuleRead for FakeCore {
    fn level(&self) -> u32 {
        crate::fake_l2::OWN_LEVEL
    }

    fn provider(&self) -> &str {
        fs_interfaces::module::SAMPLE_PROVIDER
    }

    fn rules(&self) -> &dyn RightsRules {
        &self.rules
    }

    fn declared(&self) -> &Declaration {
        &self.declared
    }

    async fn page(
        &self,
        _cx: &Context,
        q: PageQuery,
    ) -> Result<Page, fs_interfaces::module::Refusal> {
        if q.filter.is_some() {
            return Err(refusal(&crate::fake::refuse(
                "unsupported",
                501,
                "this source cannot filter",
            )));
        }
        let rows = self
            .src
            .rows(&q.form, &q.scope, q.cursor.as_bytes(), q.limit)
            .map_err(|why| refusal(&why))?;
        let mut page = Page::default();
        page.records = rows
            .rows
            .into_iter()
            .map(|row| {
                let mut v = RecordView::default();
                v.id = row.id;
                v.may = offered(CommandKind::Record);
                v.values = row.values.iter().map(|(p, t)| Value::new(p, t)).collect();
                v
            })
            .collect();
        page.total = Some(rows.total as u64);
        page.may = offered(CommandKind::Set);
        page.next = rows.next.unwrap_or_default();
        Ok(page)
    }

    async fn blob(
        &self,
        _cx: &Context,
        record: &str,
        field: &str,
    ) -> Result<Blob, fs_interfaces::module::Refusal> {
        self.src
            .check_blob(record, field)
            .map_err(|why| refusal(&why))?;
        let mut b = Blob::default();
        b.media_type = "image/png".into();
        b.bytes = crate::fake::IMAGE.to_vec();
        Ok(b)
    }

    async fn changes(
        &self,
        cx: &Context,
        q: ChangesQuery,
    ) -> Result<ChangePage, fs_interfaces::module::Refusal> {
        let (skip, limit) = window(q.cursor.as_bytes(), q.limit).map_err(|why| refusal(&why))?;
        let all = self.src.sh.changes(&q.run, &cx.claimed().program);
        let end = skip.saturating_add(limit).min(all.len());
        let mut page = ChangePage::default();
        page.changes = all
            .get(skip..end)
            .unwrap_or_default()
            .iter()
            .map(change_ref)
            .collect();
        if end < all.len() {
            page.next = end.to_string();
        }
        Ok(page)
    }

    fn feed(&self, sink: ChangeFeed) {
        self.src.sh.add_feed(sink);
    }

    /// Strict: the fake has no scopes, so only "all" (empty) is known (like `page`); everything else is `unknown-scope` 404.
    /// `Mode::LaxScope` passes the scope through (the default of the trait), so rule 6 turns red for `watch` and `changes`.
    async fn resolve_scope(
        &self,
        _cx: &Context,
        _form: &str,
        scope: &str,
    ) -> Result<String, fs_interfaces::module::Refusal> {
        if scope.is_empty() || self.src.mode == Mode::LaxScope {
            return Ok(scope.to_owned());
        }
        Err(fs_interfaces::module::Refusal::unknown_scope(
            "the fake has no scopes",
        ))
    }

    /// The Specification all modules use for scopes. The fake has no scopes, so its `ChangeRef`s carry none and a non-empty scope never
    /// gets here (`resolve_scope` refuses it); the empty scope follows everything.
    fn follows(
        &self,
        _cx: &Context,
        _form: &str,
        scope: &str,
    ) -> Result<Follow, fs_interfaces::module::Refusal> {
        Ok(Follow::in_scope(scope))
    }
}

impl ModuleCore for FakeCore {
    async fn apply(&self, sent: &Stamped) -> Result<Applied, fs_interfaces::module::Refusal> {
        *self
            .sent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(sent.clone());
        let (cx, c) = (sent.who(), &sent.command().what);
        let record = c.record.clone().unwrap_or_default();
        let args: Vec<(String, String)> = c
            .args
            .iter()
            .map(|v| (v.path.clone(), v.text.clone()))
            .collect();
        let step = c.step.clone().unwrap_or_default();
        let who = who_of(cx);
        let mode = self.src.mode;
        let out = if let Some(done) = self.src.sh.replay(mode, false, &step.run, &step.step) {
            Outcome::Done(done)
        } else {
            let out = self.src.sh.write_if(
                || self.src.effect(&c.command, &record, &args),
                &record,
                &args,
                c.expect.as_deref().unwrap_or_default(),
                &who,
                (&step.run, &step.step),
            );
            self.src.sh.note_done(&out, &c.command);
            out
        };
        outcome(out)
    }

    async fn revert(
        &self,
        cx: &Context,
        change: &str,
        step: StepRef,
        _at: Utc,
    ) -> Result<Applied, fs_interfaces::module::Refusal> {
        let Some(id) = uuid_number(change) else {
            return Err(refusal(&crate::fake::refuse(
                "unknown-change",
                404,
                "no such change",
            )));
        };
        // the rule of `ModuleCore::revert`: the command that made the change decides who may take it back
        // (a change without a recorded command is refused by `Shared::revert`)
        if let Some(command) = self.src.sh.command_of(id) {
            if self.declared.get(&command).is_none() {
                return Err(refusal(&crate::fake::refuse(
                    "not-revertible",
                    422,
                    "the command is no longer declared",
                )));
            }
            self.declared.admit(&command, cx)?;
        }
        let out = if let Some(done) = self
            .src
            .sh
            .replay(self.src.mode, true, &step.run, &step.step)
        {
            Outcome::Done(done)
        } else {
            self.src.sh.revert(id, &who_of(cx), (&step.run, &step.step))
        };
        outcome(out)
    }
}
