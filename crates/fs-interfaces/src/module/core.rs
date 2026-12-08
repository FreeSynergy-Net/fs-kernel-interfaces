//! What a module delivers to the wrapper: its reading half ([`ModuleRead`]) and its changing half ([`ModuleCore`]).
//!
//! Pattern: Template Method (steps) - the module delivers only reading, changing, taking back, its rules and its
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

use fs_types::Utc;

use super::{
    Applied, Blob, ChangePage, ChangeRef, ChangesQuery, Context, Declaration, Follow, Page,
    PageQuery, Refusal, RightsRules, StepRef,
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

    /// Take a change back (the whole unit). `at` is the instant the rules were asked for.
    ///
    /// No [`Stamped`] here: a stamp is made from a DECLARED command, and `revert` names a change, not a command -
    /// the wrapper asks the rules under its own key [`REVERT_COMMAND`](super::REVERT_COMMAND), and only the module finds in its change record
    /// which command and kind that change was.
    ///
    /// Therefore the module asks what the wrapper could not: BEFORE it takes anything back it finds the command
    /// that made the change and asks [`Declaration::admit`](super::Declaration::admit) with that key and `cx`. The undo
    /// of a command for people only is for a person at their own connection only - not for a bot and not for a run,
    /// whoever started it - and so is the undo of that undo.
    ///
    /// What is unknown closes: a change whose command the module cannot find, or whose command is no longer declared,
    /// is taken back by NOBODY, the person included (`not-revertible`). The module asks this before `admit`, which
    /// would answer `unknown-command` for such a key. The kit rows HR0-HR3 hold the people-only rule for every module
    /// that declares a command for people only.
    ///
    /// # Errors
    /// [`Refusal`]: `forbidden` 403 (`human-only`), `not-revertible`, `conflict`, `gone`.
    async fn revert(
        &self,
        cx: &Context,
        change: &str,
        step: StepRef,
        at: Utc,
    ) -> Result<Applied, Refusal>;
}
