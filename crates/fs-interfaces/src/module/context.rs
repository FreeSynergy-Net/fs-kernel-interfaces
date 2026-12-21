//! Who asks: the `Context` of one connection.
//!
//! Pattern: Context Object - who, over which way, with which program, on which device; built ONLY on the module side from
//! the connection. Deviation: never a parameter of the caller; what the program says about itself (`Claimed`, from
//! `introduce`) counts for history and undo, never for rights. Which living connection it is says [`ConnectionMark`], made by the
//! layer that owns the connection ([`Connection`]). Which program the connection belongs to is [`Context::program`], written
//! by that same layer; it is not `Claimed::program`.

use std::sync::{Arc, Weak};

use fs_types::PersonRef;

use super::{Claimed, Initiator, ModuleSeat, ProgramName};
use crate::object::ProfileRef;

/// Pattern: Context Object - who asks, for ONE connection until it ends.
///
/// The fields are private: they are read with the functions below and written only by the makers [`Context::from_connection`],
/// [`Context::over`], [`Context::in_run`], [`Context::of_program`], [`Context::as_module_seat`], [`Context::started_by`], [`Context::as_ai`] and [`Context::with_claimed`]. Whoever holds a context (or a clone) cannot turn
/// a bot into a person or take a run off it:
///
/// ```compile_fail,E0616
/// use fs_kernel_interfaces::module::{Actor, Context};
/// fn forge(cx: &mut Context) {
///     cx.actor = Actor::Person;
/// }
/// ```
///
/// ```compile_fail,E0616
/// fn forge(cx: &mut fs_kernel_interfaces::module::Context) {
///     cx.run = None;
/// }
/// ```
///
/// ```compile_fail,E0616
/// fn forge(cx: &mut fs_kernel_interfaces::module::Context) {
///     cx.program = None;
/// }
/// ```
///
/// ```compile_fail,E0616
/// fn forge(cx: &mut fs_kernel_interfaces::module::Context) {
///     cx.initiator = Some(fs_kernel_interfaces::module::Initiator::Person);
/// }
/// ```
///
/// Honest limits: `from_connection` is `pub`, so the type itself does NOT stop a caller from building a NEW context. The
/// protection is architecture: modules get a `&Context` only from `fs_rpc::Guarded`, which builds it once per connection in
/// `bootstrap` from the system's answer; no contract method takes a context from a call argument, and the gate `doors`
/// lists who may call the makers.
/// A module never keeps a "current user" of its own (Stufe 4 rule, S3 C2).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Context {
    caller: Caller,
    pub(super) actor: Actor,
    person: PersonRef,
    claimed: Claimed,
    pub(super) run: Option<ProfileRef>,
    program: Option<ProgramName>,
    // Boxed: a seat is rare, and a context is held by every future that serves a call (keeps them under the large-future limit).
    pub(super) module: Option<Box<ModuleSeat>>,
    link: ConnectionMark,
    // Who started it, written by the door only (see `initiator.rs`).
    pub(super) initiator: Option<Initiator>,
}

impl Context {
    /// The context of a new connection: `claimed` is empty. Only the layer that owns the connection calls this.
    #[must_use]
    pub fn from_connection(caller: Caller, actor: Actor, person: PersonRef) -> Self {
        Self {
            caller,
            actor,
            person,
            claimed: Claimed::default(),
            run: None,
            program: None,
            module: None,
            link: ConnectionMark::default(),
            initiator: None,
        }
    }

    /// How the request came in (the system says who).
    #[must_use]
    pub fn caller(&self) -> &Caller {
        &self.caller
    }

    /// A person or a bot, from the connection. For "a person themselves" ask [`Context::in_person`], not this alone.
    #[must_use]
    pub fn actor(&self) -> Actor {
        self.actor
    }

    /// The person this connection acts for, from the connection (never from an argument).
    #[must_use]
    pub fn person(&self) -> &PersonRef {
        &self.person
    }

    /// What the program says about itself (`introduce`); empty until then. Never a right.
    #[must_use]
    pub fn claimed(&self) -> &Claimed {
        &self.claimed
    }

    /// The profile of the run this connection belongs to, fixed by whoever made the connection; `None` = no run (a person
    /// working in their own program). It only ever narrows: a bot without one is NOT free, the receiving end refuses it.
    ///
    /// It is a NAME, not a permit. For a run started by a run it is the profile that run ASKED for; what it may do is
    /// the overlap with every profile above it, and only the receiving end keeps that. A `Context` does not say today
    /// whether a run stands above this one, so the name may have been chosen by a run. Therefore: a module never
    /// decides a right by this name, and whatever it reads under this name (its own subject: HOW it works) must be safe
    /// for any run to choose - it never grants anything. What a run may do comes only from the permit the receiving
    /// end applied before the module was asked.
    #[must_use]
    pub fn run(&self) -> Option<&ProfileRef> {
        self.run.as_ref()
    }

    /// The same context, tied to the living connection `of`. Only the layer that owns the connection calls this, once,
    /// when the connection is made, and keeps `of` until the connection ends. A context that is already tied KEEPS its
    /// connection: nothing moves a context onto another one.
    #[must_use]
    pub fn over(mut self, of: &Connection) -> Self {
        if self.link.0.is_none() {
            self.link = of.link();
        }
        self
    }

    /// The same person at their own seat, over ANOTHER living connection `own` (a person's second connection: for example the
    /// host connection of a program that works for them). Every field is copied, the initiator stamp included; only the
    /// connection is swapped. `None` unless [`Context::in_person`] AND the initiator is a person: a run, a module seat and an AI seat (stamped `Ai`, though the actor is a person) get no copy. Only the
    /// layer that owns `own` calls this; it moves nothing onto a connection the caller does not own.
    #[must_use]
    pub fn reconnected(&self, own: &Connection) -> Option<Self> {
        if !self.in_person() || self.initiator() != Initiator::Person {
            return None;
        }
        let mut copy = self.clone();
        copy.link = own.link();
        Some(copy)
    }

    /// Which connection this context came over. Whatever must belong to ONE connection and end with it (an open
    /// transaction of `object::os`) keeps a clone and asks [`ConnectionMark::same`] and [`ConnectionMark::living`]; the sender alone does not
    /// say it, every program of one person is the same sender.
    #[must_use]
    pub fn link(&self) -> &ConnectionMark {
        &self.link
    }

    /// The same connection as the seat of a RUN under `profile`. Only the layer that owns the connection calls this, once, when
    /// the connection is made; no contract method takes a profile from a call argument, the trail or the values of the caller.
    /// A context that already belongs to a run KEEPS its profile: replacing it could widen what the run may do.
    #[must_use]
    pub fn in_run(mut self, profile: ProfileRef) -> Self {
        self.run.get_or_insert(profile);
        self
    }

    /// The same connection as the one of the program `program`. Only the layer that owns the connection calls this, with
    /// what IT knows about the host that holds the connection (the program identity the host was started with). It is never
    /// copied from a call argument of the sender: [`Claimed::program`] is such an argument and is not this. A door that
    /// cannot tell does not call it. A context that already names a program KEEPS it, as at [`Context::in_run`].
    #[must_use]
    pub fn of_program(mut self, program: ProgramName) -> Self {
        self.program.get_or_insert(program);
        self
    }

    /// The calling program, as the door wrote it; `None` = no program is known.
    ///
    /// **`None` is never "any program" and never "all programs": whoever decides by the program treats `None` as READ
    /// ONLY.** `Some` says for which program a value is meant; by itself it grants nothing (what a program may do beyond
    /// its own is decided elsewhere, and never for a run or a bot because of this name).
    ///
    /// Honest limit: it is the attestation of the host. Every process of one system user could open the same data without
    /// asking; it is not a wall between programs of one person.
    #[must_use]
    pub fn program(&self) -> Option<&ProgramName> {
        self.program.as_ref()
    }

    /// The module whose seat this connection is, as the door wrote it; `None` = no module seat (a person, a bot, a run, or a
    /// door that could not tell). Never a right by itself: what the seat may call is its permit profile ([`ModuleSeat::profile`]).
    #[must_use]
    pub fn module_seat(&self) -> Option<&ModuleSeat> {
        self.module.as_deref()
    }

    /// The same connection as the seat of the module `seat`. Only the layer that owns the connection calls this, once, with
    /// what IT proved about the peer ([`ModuleSeat::verified_by_door`]); it is never copied from a call argument. A context that
    /// already holds a seat KEEPS it, as at [`Context::in_run`]. The door makes such a context a bot's and stamps it WITHOUT
    /// [`Context::in_run`]: a seat that sits in a run is refused (`seat-only`), so the shape of the read-link seat (its profile in a run) must NOT
    /// be copied; the standing profile `seat.<provider>` is checked without a run.
    #[must_use]
    pub fn as_module_seat(mut self, seat: ModuleSeat) -> Self {
        self.module.get_or_insert_with(|| Box::new(seat));
        self
    }

    /// Whether a person acts here THEMSELVES: the actor is a person AND the connection belongs to no run (a workflow step on a
    /// person's seat carries the person, but nobody typed it) AND it is no module's seat (a module is never a person). The ONE place of this sentence: a module asks it for what only
    /// a person in person may do, and never puts it together from
    /// [`actor`](Self::actor) and [`run`](Self::run). `false` for everything that is not proven a person. It says nothing about WHICH person and nothing about whether the connection still lives ([`Context::link`]).
    #[must_use]
    pub fn in_person(&self) -> bool {
        self.actor == Actor::Person && self.run.is_none() && self.module.is_none()
    }

    /// Whether this connection is the seat of a run, whoever the actor is. Not a right: what the run may do is the permit
    /// the receiving end applied before; a module asks this only to tell "a person themselves" from "a run on their seat".
    #[must_use]
    pub fn in_a_run(&self) -> bool {
        self.run.is_some()
    }

    /// The same connection after `introduce`: replaces `claimed` only, no right changes with it.
    #[must_use]
    pub fn with_claimed(mut self, claimed: Claimed) -> Self {
        self.claimed = claimed;
        self
    }
}

/// Pattern: RAII guard (Identity Object) - ONE living connection, held by the layer that owns it (the receiving end of a
/// socket; in link mode the dispatcher, for as long as the calling program is linked in). It cannot be copied, nothing a
/// sender writes can name it, and dropping it ends the connection for everything that asks its [`ConnectionMark`].
#[derive(Debug, Default)]
pub struct Connection(Arc<()>);

impl Connection {
    /// A new connection, different from every other.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The mark of this connection, as a [`Context`] carries it.
    #[must_use]
    pub fn link(&self) -> ConnectionMark {
        ConnectionMark(Some(Arc::downgrade(&self.0)))
    }
}

/// Pattern: Identity Object - the mark of one connection in a [`Context`]. It says two things and nothing else: whether
/// two contexts came over the SAME connection, and whether that connection still lives. No right follows from it.
///
/// A context that was never tied to a connection ([`Context::over`]) carries the empty mark: it is the same as nothing,
/// not even as itself, and never lives - whoever needs a connection refuses such a sender.
///
/// Honest limit, as for [`Context`]: a holder of a context can clone its mark. The protection is architecture - a module
/// sees only the contexts of commands sent to it, and only the owning layer builds one.
#[derive(Clone, Debug, Default)]
pub struct ConnectionMark(Option<Weak<()>>);

impl ConnectionMark {
    /// Whether `other` is the mark of the same connection. Two empty marks are NOT the same.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Weak::ptr_eq(a, b),
            _ => false,
        }
    }

    /// Whether the connection still lives (its [`Connection`] was not dropped).
    #[must_use]
    pub fn living(&self) -> bool {
        self.0.as_ref().is_some_and(|c| c.strong_count() > 0)
    }
}

/// Pattern: State - how the request came in; open for origins without a living caller.
/// Deviation: no branch "from the server" as the only source of rights; a server is just another participant (user 65, mesh).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Caller {
    /// A living connection; the system says who (fs-rpc `transport/peer.rs`: uid/SID). Single place and device.
    Connection {
        /// The system id (uid or SID) as text.
        system_id: String,
        /// The system name, where known.
        system_name: Option<String>,
    },
    // Appended later, not now: Token { issuer, subject } (OIDC), Imported { origin, via } (S1 E4), Signed { by, key } (mesh, 0067).
}

/// Pattern: Value Object - a person or a bot. Same content as fs-settings `Actor`; fs-settings switches to this one later (card).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Actor {
    /// A human.
    Person,
    /// A program acting on its own.
    Bot,
}
