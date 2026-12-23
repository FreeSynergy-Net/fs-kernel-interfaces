//! Pattern: Abstract Factory - what an implementation fills in so that [`run_proofs`](super::run_proofs) can drive it.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use fs_kernel_types::PersonRef;

use crate::module::{Actor, Refusal};
use crate::object::{Command, Dispatch, KindName, LINKED, Link, PROCESS, Reply, Sight};

/// After this much time a proof is dead: our reading of "a proof lives seconds" (rule 2).
pub const OLD: Duration = Duration::from_secs(60);

/// A local future that is not a refusal-or-value [`Reply`].
pub type Pending<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// The two link modes of `object::Dispatch`. A closed set: a module is linked in or behind a socket. It has no words of
/// its own: [`LinkMode::way`] gives the way word of the link plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkMode {
    /// The owner is linked into the process; the composition root stamps the link.
    Linked,
    /// The owner is behind a socket; the peer check says who is there.
    Socket,
}

impl LinkMode {
    /// The way word of this mode in a [`LinkPlan`](crate::object::LinkPlan): [`LINKED`] or [`PROCESS`]. The words stand
    /// once, in the link plan.
    #[must_use]
    pub const fn way(self) -> &'static str {
        match self {
            Self::Linked => LINKED,
            Self::Socket => PROCESS,
        }
    }
}

/// Which connection to the owner the kit speaks over. Every seat is its OWN connection; who it is comes from the
/// connection, never from a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProofSeat {
    /// A person's own program: [`ProofScene::person`]. Asks for proofs.
    Asker,
    /// Another person over another connection: [`ProofScene::other_person`]; sees [`ProofScene::seen`] too.
    OtherAsker,
    /// A run (a bot with a run profile) of [`ProofScene::person`], who would see the object.
    RunAsker,
    /// The link of the module [`ProofScene::audience`], stamped with that provider key.
    Audience,
    /// The link of ANOTHER module, [`ProofScene::bystander`].
    Bystander,
    /// A redeemer the owner has no module identity for.
    Nameless,
    /// A run seat that carries the identity of the audience.
    RunAudience,
}

/// Pattern: Parameter Object - the names the world was built with.
#[derive(Clone, Debug)]
pub struct ProofScene {
    /// The kind the owner serves.
    pub kind: KindName,
    /// A record of it that both asking persons see.
    pub seen: String,
    /// Another record they see.
    pub other_seen: String,
    /// A record that exists and that the asker may NOT see.
    pub unseen: String,
    /// An id that names no record.
    pub unknown: String,
    /// A kind the owner does not serve (the kit puts a stranger on it).
    pub other_kind: KindName,
    /// The provider key the proofs are meant for.
    pub audience: String,
    /// The provider key of another module.
    pub bystander: String,
    /// The person of the asker.
    pub person: PersonRef,
    /// The person of the other asker.
    pub other_person: PersonRef,
    /// The most live proofs per asker and connection (rule 5), 1 to 1024. The door's budget must allow one more.
    pub cap: usize,
}

/// What the receiving end kept of one command: everything it stored, logged or traced, as text, and every command it
/// would replay.
#[derive(Clone, Debug, Default)]
pub struct WrittenDown {
    /// Rows, log lines, traces. At least one names the command key.
    pub texts: Vec<String>,
    /// The commands kept for a replay, as they would be sent again.
    pub replayable: Vec<Command>,
}

/// Pattern: Abstract Factory - one per implementation. No method has a default.
pub trait ProofFixture {
    /// A FRESH world (empty table) with the owner linked in. Every implementation has one: this half is never skipped.
    fn linked(&self) -> Pending<'_, Box<dyn ProofWorld>>;

    /// The socket half: its worlds, or the written statement that there are none yet.
    fn socket(&self) -> SocketSide<'_>;
}

/// Pattern: Abstract Factory - the worlds behind a socket. Who has this has to deliver a world: there is no "not today".
pub trait SocketWorlds {
    /// A FRESH world (empty table) with the owner behind a socket.
    fn open(&self) -> Pending<'_, Box<dyn ProofWorld>>;
}

/// Pattern: Null Object (named) - what a fixture says about its socket half. A closed set, read in ONE place
/// ([`run_proofs`](super::run_proofs)); `NoneUntilOe2` goes away with the wire of OE-2.
#[derive(Clone, Copy)]
pub enum SocketSide<'a> {
    /// There is a socket world: every row runs in it too.
    Worlds(&'a dyn SocketWorlds),
    /// There is none: the row "both link modes" is reported as skipped, with
    /// [`NO_SOCKET`](super::NO_SOCKET). A green run then says NOTHING about a socket.
    NoneUntilOe2,
}

/// Pattern: Abstract Factory - One owner with its table, the seats to it, and the receiving side. No method has a default: every row must run
/// against code of the implementation.
pub trait ProofWorld {
    /// The names of this world.
    fn scene(&self) -> &ProofScene;

    /// The link of `seat` to the owner.
    fn seat(&self, seat: ProofSeat) -> &dyn Dispatch;

    /// Let `by` pass on the clock of the table.
    fn pass_time(&self, by: Duration) -> Pending<'_, ()>;

    /// The steps the owner's door took since the last call (profile, budget, rules, lookups), by NAME - never with the
    /// id of a record in it.
    fn take_door_steps(&self) -> Vec<String>;

    /// The routing a redeeming module is handed at its start (the owner of [`ProofScene::kind`] as the audience), with
    /// `stranger` installed next to it as the provider of [`ProofScene::other_kind`].
    ///
    /// # Errors
    /// What the composition refuses; the row is then red.
    #[allow(clippy::result_large_err)]
    fn route(&self, stranger: Box<dyn Link>) -> Result<Box<dyn Dispatch + '_>, Refusal>;

    /// The receiving module takes `command`: for the parameter `param`, which declares `sees`, it picks the proof and
    /// redeems it as the audience, expecting `expected`, for a caller stamped `actor` / `person`.
    fn receive<'a>(
        &'a self,
        command: &'a Command,
        param: &'a str,
        expected: Sight,
        actor: Actor,
        person: PersonRef,
    ) -> Reply<'a, Sight>;

    /// A command the receiving end accepts and records (without proofs; the kit adds one).
    fn recorded_command(&self) -> Command;

    /// Send `command` through the receiving end and hand back everything that was kept of it.
    fn write_down(&self, command: Command) -> Pending<'_, WrittenDown>;
}
