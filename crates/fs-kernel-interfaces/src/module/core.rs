//! What a module delivers to the wrapper: its reading half ([`ModuleRead`]) and its changing half ([`ModuleCore`]).
//!
//! Pattern: Template Method (steps) - the module delivers only reading, changing, taking back (and which command made
//! a change), its rules and its
//! declaration; the order declared -> check -> stamp -> change -> record -> report stands ONCE in `fs_rpc::Guarded<M>`.
//! Deviation: no default flow in the traits (overridable, so the check could be skipped), a generic wrapper instead;
//! not `dyn`-capable (async methods, the wrapper is generic).
//!
//! **The wrapper stamps, not the module.** With the required [`Declaration`] the wrapper knows kind and activity of
//! a command, builds the [`Command`](crate::object::Command), puts in the trail of the run and the instant it asked
//! the rules for, and hands the module a [`Stamped`]: one stamp per command, made by the one type that holds the
//! connection.
//!
//! Condition for both halves: a module runs in the `LocalSet` of the wrapper (capnp-rpc, `spawn_local`); its futures
//! are not `Send` and it must not `tokio::spawn` its own work that needs `&self`.

use fs_kernel_types::contract_name::{CheckedName, ProviderName};
use fs_kernel_types::{TypeProblem, Utc};

use super::{
    Applied, Blob, ChangePage, ChangeRef, ChangesQuery, ClearedRevert, Context, Declaration,
    Follow, FormEntry, Page, PageQuery, Refusal, RightsRules, SourceLevel, StepRef,
};
use crate::object::{ConditionMaker, Registry, Stamped};

/// Pattern: Observer - a callback and no stream type, so this crate gets no new dependency (decision S4-1).
/// Where the module pushes every change (for `watch`); the wrapper filters per subscriber.
/// Not `Send`/`Sync`: it runs in the `LocalSet` of the wrapper (capnp-rpc), never on another thread.
/// The sink is called SYNCHRONOUSLY from inside the change, so it must be quick and must not block. The module calls it
/// without holding any of its own locks (otherwise a sink that calls back into the module could deadlock); the sink itself
/// must not call back into the module.
pub type ChangeFeed = Box<dyn Fn(&ChangeRef)>;

/// Pattern: Observer, second event (like `onError` in Reactive Streams) - the module tells the wrapper that its feed lost changes
/// or ended, so the wrapper can end the subscriptions instead of letting them miss changes silently.
/// New kinds may come (append only), so match with a wildcard arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FeedLoss {
    /// The source of the module was too slow: `missed` changes were dropped before they reached the feed.
    Lagged {
        /// How many changes were lost.
        missed: u64,
    },
    /// The source of the module is gone: no change will come any more.
    Closed,
}

/// Pattern: Observer (the `onError` callback) - where the module reports a [`FeedLoss`]; same rules as [`ChangeFeed`] (not `Send`, called
/// synchronously and without holding a lock of the module, the callback does not call back into the module).
pub type FeedBreak = Box<dyn Fn(FeedLoss)>;

/// Pattern: Strategy (the reading half of a module) - what a module shows and what it declares. Everything a wrapper
/// needs BEFORE it lets a command through is here; nothing here changes data.
///
/// A module never checks rights in these methods: [`rules`](ModuleRead::rules) are asked by the wrapper.
/// `cx` is always the context of the connection (see [`Context`]); a module keeps no "current user".
#[allow(async_fn_in_trait)]
pub trait ModuleRead: 'static {
    /// The own `FormSource` level of the module (a number, not the constant of the contract).
    fn level(&self) -> u32;

    /// The id of the module as provider (`AppStream` id).
    fn provider(&self) -> &str;

    /// [`ModuleRead::level`] as an object; new code asks this one.
    fn source_level(&self) -> SourceLevel {
        SourceLevel::from_wire(self.level())
    }

    /// [`ModuleRead::provider`] as a checked name; new code asks this one.
    ///
    /// # Errors
    /// The module's id is no [`ProviderName`]. Whoever asks refuses; it never falls back to another name.
    fn provider_name(&self) -> Result<ProviderName, TypeProblem> {
        ProviderName::parse(self.provider())
    }

    /// The rules of this module.
    fn rules(&self) -> &dyn RightsRules;

    /// What the module declares about its commands. REQUIRED, no default: a module without a declaration does not
    /// build. The wrapper asks it before the rules ([`Declaration::admit`]): a key that is not in it is
    /// `unknown-command` 404 and reaches neither the rules nor the module; a command declared human-only is refused
    /// for everyone who is not a person at their own connection (a bot, and a run on a person's context).
    fn declared(&self) -> &Declaration;

    /// The filter leaf makers of `form`: their keys are the `filters` of the form (`catalog/forms.json` is the
    /// published copy). `None` = the form takes no `where` (the default: the safe side). The wrapper applies them
    /// itself, after its cut, to the shown values of a record (`about.record`, `about.kind`, `about.value.<path>`);
    /// a maker reads these facts and nothing else. A module is never handed a `where`.
    fn filters(&self, _form: &str) -> Option<&Registry<dyn ConditionMaker>> {
        None
    }

    /// [`filters`](ModuleRead::filters) of the entry that answers `query` (type and form, [`PageQuery::pick`]). The wrapper
    /// asks THIS one. The default asks by the form alone; a module that serves one form for several types overrides it.
    fn filters_for(&self, query: &PageQuery) -> Option<&Registry<dyn ConditionMaker>> {
        self.filters(&query.form)
    }

    /// One page of records of a form, unfiltered: [`PageQuery::filter`] is always `None` here. The wrapper cuts the
    /// page (read right, hidden fields) and filters what is left.
    ///
    /// # Errors
    /// [`Refusal`]: unknown form or scope, bad cursor.
    async fn page(&self, cx: &Context, query: PageQuery) -> Result<Page, Refusal>;

    /// The bytes of a binary field.
    ///
    /// # Errors
    /// [`Refusal`]: unsupported, or no such record or field.
    async fn blob(&self, cx: &Context, record: &str, field: &str) -> Result<Blob, Refusal>;

    /// The changes of the asking program, or of one run.
    ///
    /// # Errors
    /// [`Refusal`]: bad cursor.
    async fn changes(&self, cx: &Context, query: ChangesQuery) -> Result<ChangePage, Refusal>;

    /// Register `sink` for every change of this module; the wrapper filters per subscriber.
    ///
    /// # Panics
    /// An implementation that starts its pump with `tokio::task::spawn_local` panics when called outside a `LocalSet`; the wrapper
    /// `fs_rpc::Guarded` calls `feed` in `new`/`with_clock`, so build it inside the `LocalSet` of the module.
    fn feed(&self, sink: ChangeFeed);

    /// Pattern: Observer, second event - register where the module reports that its feed lost changes or ended ([`FeedLoss`]).
    /// Default body does nothing (Null Object): a module without a broadcast source loses nothing.
    /// The wrapper registers this BEFORE [`feed`](ModuleRead::feed). After `FeedLoss::Closed` the module calls nothing any more.
    fn on_feed_break(&self, _sink: FeedBreak) {}

    /// Pattern: Repository (lookup by key); deviation: it returns only the canonical id, not a record. Resolves the `scope` of a `watch`
    /// or `changes` call (a name or an id, as the caller wrote it) to the fixed id of the scope (a board UUID, not its name), so a
    /// subscription survives a rename. The default is a module without scopes: empty stays empty, every non-empty scope
    /// is unknown (the closed side).
    /// A module with scopes overrides it. Empty `scope` means "all" and stays empty. An unknown scope is `Err(Refusal::unknown_scope(..))`
    /// (404), never passed through and never [`Follow::all`]. The wrapper asks this BEFORE [`follows`](ModuleRead::follows) and
    /// passes the returned id to it and to [`ChangesQuery::scope`]; `page` is not affected (the module checks its scope itself there).
    ///
    /// # Errors
    /// [`Refusal`]: unknown scope (`unknown-scope`, 404).
    async fn resolve_scope(
        &self,
        _cx: &Context,
        _form: &str,
        scope: &str,
    ) -> Result<String, Refusal> {
        if scope.is_empty() {
            return Ok(String::new());
        }
        Err(Refusal::unknown_scope("this module has no scopes"))
    }

    /// Pattern: Specification - which changes of `form` and `scope` a subscriber (`watch`) or a query (`changes`) sees; the wrapper
    /// stores it per subscriber and filters the feed and the page of `changes` with [`Follow::admits`].
    /// The default follows everything. A module with scopes overrides it, usually with [`Follow::in_scope`]. Empty `form` and
    /// `scope` mean "all". `scope` is the id that [`resolve_scope`](ModuleRead::resolve_scope) returned. Stays synchronous and
    /// pure: existence and ids are `resolve_scope`'s job.
    ///
    /// # Errors
    /// [`Refusal`]: unknown form or scope (like `page`).
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of every method of this trait (the async ones are not linted)
    fn follows(&self, _cx: &Context, _form: &str, _scope: &str) -> Result<Follow, Refusal> {
        Ok(Follow::all())
    }

    /// Pattern: Null Object - the `forms.json` entries a module hands the starter when it has no `catalog/forms.json` of its own (a sheet
    /// module: its host derives them). The default is the empty list: a module that ships its file is unchanged and the starter reads the
    /// file. Pure and synchronous; it never reads data.
    fn forms(&self) -> Vec<FormEntry> {
        Vec::new()
    }
}

/// Pattern: Strategy (the changing half) - a module that also takes commands. Served ONLY behind the wrapper
/// (`fs_rpc::Guarded`), which made `sent`: declared, human-only, profile and rules were asked before.
///
/// A module never checks rights here and never stamps: it has no clock of its own for a command and no way to a
/// sender but [`Stamped::who`].
#[allow(async_fn_in_trait)]
pub trait ModuleCore: ModuleRead {
    /// Run a command (writes through fs-objects `write_by`, which records the change in the same transaction).
    /// `sent` is the complete activity: who ([`Stamped::who`]: from the connection, never from an argument), when
    /// ([`Stamped::at`]: the SAME instant the rules were asked for), what (`sent.command().what`), under which
    /// workflows (`sent.command().trail`: the trail of the run, empty for a person's own connection).
    ///
    /// # Errors
    /// [`Refusal`]: bad arguments, conflict (`expect` no longer true).
    async fn apply(&self, sent: &Stamped) -> Result<Applied, Refusal>;

    /// [`apply`](ModuleCore::apply) for a command that comes WITH bytes the caller serves (`invokeWithBlob`): the module PULLS them from
    /// `source` (size first, counted while reading, its own time limits, nothing used before the last chunk is verified). The default
    /// refuses: a module that does not take bytes needs no code, and a new method never breaks one.
    ///
    /// # Errors
    /// [`Refusal`]: `unsupported` unless the module takes bytes; else as `apply`.
    async fn apply_with_blob(
        &self,
        sent: &Stamped,
        source: &impl super::PulledBlob,
    ) -> Result<Applied, Refusal> {
        let _ = (sent, source);
        Err(Refusal::saying(&super::kinds::UNSUPPORTED, ""))
    }

    /// Take a change back (the whole unit). WHICH change and for WHOM stand in `cleared`, and nowhere else:
    /// [`ClearedRevert::change`](super::ClearedRevert::change), [`ClearedRevert::cx`](super::ClearedRevert::cx). The
    /// only way to a [`ClearedRevert`](super::ClearedRevert) is [`admit_revert`](super::admit_revert). `at` is the instant the rules were asked for.
    ///
    /// No [`Stamped`] here: a stamp is made from a DECLARED command, and `revert` names a change, not a command.
    /// The wrapper asks the rules under its own key [`REVERT_COMMAND`](super::REVERT_COMMAND) and then
    /// [`admit_revert`](super::admit_revert), which finds the command with [`command_of`](ModuleCore::command_of) and
    /// asks the declaration. So the module asks nothing about the sender here: who may take back a command for people
    /// only is decided ONCE, before this call. A delegating module hands `cleared` on.
    ///
    /// # Errors
    /// [`Refusal`]: `unknown-change` 404, `not-revertible`, `conflict`, `gone`.
    async fn revert(
        &self,
        cleared: ClearedRevert<'_>,
        step: StepRef,
        at: Utc,
    ) -> Result<Applied, Refusal>;

    /// Pattern: Repository (lookup by key) - the key of the command that made `change` (the `activity` of a
    /// [`ChangeRef`](super::ChangeRef)). REQUIRED, no default: the wrapper can only keep "the undo of a command for
    /// people only is for people only" with a true answer. It stands in this half and not in [`ModuleRead`] because
    /// only a module that takes changes back has something to answer, and the one asker is the way to `revert`.
    ///
    /// For an undo (`revert` of a change, and `revert` of that, however deep) it answers the ORIGINAL command, so
    /// taking an undo back is no way around the rule of that command. The key is the one the change was made with, also
    /// when it is not declared any more.
    ///
    /// `Ok(None)` is the one answer for everything the module cannot name to this connection: no such change, a text
    /// that is no change id, a change whose command is not recorded, and a change `cx` may not read. They must not be
    /// told apart, not by the answer and not by an error, so nobody learns here whether a foreign record exists. The
    /// rights are those of reading the change: what [`changes`](ModuleRead::changes) or [`page`](ModuleRead::page)
    /// would never show this connection is `None`. The answer is for the wrapper; it is not sent to the caller.
    /// This changes nothing.
    ///
    /// # Errors
    /// [`Refusal`]: only when the lookup itself fails (the change record cannot be read). The wrapper then takes
    /// nothing back.
    async fn command_of(&self, cx: &Context, change: &str) -> Result<Option<String>, Refusal>;
}
