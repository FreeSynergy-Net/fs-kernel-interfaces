//! The fixture of the fake: what fs-rpc writes for its real table.

use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{CheckedName, KindName};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use fs_kernel_interfaces::module::{Actor, Refusal};
use fs_kernel_interfaces::object::{
    Command, Dispatch, Link, Pending, ProofFixture, ProofScene, ProofSeat, ProofWorld, Redeem,
    Reply, Router, Sight, SocketSide, SocketWorlds, WrittenDown, not_shown,
};
use fs_kernel_types::PersonRef;

use super::fake::{AUDIENCE, BYSTANDER, CAP, Flaw, Seat, Table, asker, other};

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

pub struct Fake(pub Flaw);

impl ProofFixture for Fake {
    fn linked(&self) -> Pending<'_, Box<dyn ProofWorld>> {
        let flaw = self.0;
        Box::pin(async move { Box::new(World::new(flaw)) as Box<dyn ProofWorld> })
    }

    fn socket(&self) -> SocketSide<'_> {
        SocketSide::Worlds(self)
    }
}

impl SocketWorlds for Fake {
    fn open(&self) -> Pending<'_, Box<dyn ProofWorld>> {
        // a socket that loses the one-time use: the modes then differ
        let flaw = match self.0 {
            Flaw::SocketDiffers => Flaw::Reusable,
            flaw => flaw,
        };
        Box::pin(async move { Box::new(World::new(flaw)) as Box<dyn ProofWorld> })
    }
}

/// The fake as an implementation without a socket.
pub struct LinkedOnly(pub Flaw);

impl ProofFixture for LinkedOnly {
    fn linked(&self) -> Pending<'_, Box<dyn ProofWorld>> {
        let flaw = self.0;
        Box::pin(async move { Box::new(World::new(flaw)) as Box<dyn ProofWorld> })
    }

    fn socket(&self) -> SocketSide<'_> {
        SocketSide::NoneUntilOe2
    }
}

const SEATS: [ProofSeat; 7] = [
    ProofSeat::Asker,
    ProofSeat::OtherAsker,
    ProofSeat::RunAsker,
    ProofSeat::Audience,
    ProofSeat::Bystander,
    ProofSeat::Nameless,
    ProofSeat::RunAudience,
];

struct World {
    scene: ProofScene,
    table: Rc<RefCell<Table>>,
    seats: Vec<Seat>,
    flaw: Flaw,
}

impl World {
    fn new(flaw: Flaw) -> Self {
        let table = Rc::new(RefCell::new(Table::default()));
        let seats = SEATS
            .map(|seat| Seat {
                table: Rc::clone(&table),
                seat,
                flaw,
            })
            .to_vec();
        let scene = ProofScene {
            kind: kn("Task"),
            seen: "t1".into(),
            other_seen: "t2".into(),
            unseen: "secret".into(),
            unknown: "gone".into(),
            other_kind: kn("Note"),
            audience: AUDIENCE.into(),
            bystander: BYSTANDER.into(),
            person: asker(),
            other_person: other(),
            cap: CAP,
        };
        Self {
            scene,
            table,
            seats,
            flaw,
        }
    }

    fn at(&self, seat: ProofSeat) -> &Seat {
        let found = self.seats.iter().find(|s| s.seat == seat);
        found.expect("every seat is built")
    }
}

/// A routing that is no routing by kind: it asks whoever says yes.
struct AskAll<'a> {
    owner: &'a Seat,
    stranger: Box<dyn Link>,
}

impl Dispatch for AskAll<'_> {
    fn send(&self, command: Command) -> Reply<'_, fs_kernel_interfaces::module::Applied> {
        self.owner.send(command)
    }

    fn page<'a>(
        &'a self,
        kind: &'a KindName,
        query: fs_kernel_interfaces::module::PageQuery,
    ) -> Reply<'a, fs_kernel_interfaces::module::Page> {
        self.owner.page(kind, query)
    }

    fn tree(
        &self,
        ask: fs_kernel_interfaces::object::TreeAsk,
    ) -> Reply<'_, fs_kernel_interfaces::object::Node> {
        self.owner.tree(ask)
    }

    fn redeem(&self, redeem: Redeem) -> Reply<'_, Sight> {
        Box::pin(async move {
            let theirs = self.stranger.redeem(redeem.clone()).await;
            let ours = self.owner.redeem(redeem).await;
            ours.or(theirs)
        })
    }
}

impl ProofWorld for World {
    fn scene(&self) -> &ProofScene {
        &self.scene
    }

    fn seat(&self, seat: ProofSeat) -> &dyn Dispatch {
        self.at(seat)
    }

    fn pass_time(&self, by: Duration) -> Pending<'_, ()> {
        Box::pin(async move { self.table.borrow_mut().now += by })
    }

    fn take_door_steps(&self) -> Vec<String> {
        std::mem::take(&mut self.table.borrow_mut().door)
    }

    fn route(&self, stranger: Box<dyn Link>) -> Result<Box<dyn Dispatch + '_>, Refusal> {
        let owner = self.at(ProofSeat::Audience);
        if self.flaw == Flaw::AsksEveryone {
            return Ok(Box::new(AskAll { owner, stranger }));
        }
        let mut router = Router::new();
        router.add(Box::new(owner.clone()))?;
        router.add(stranger)?;
        Ok(Box::new(router))
    }

    fn receive<'a>(
        &'a self,
        command: &'a Command,
        param: &'a str,
        expected: Sight,
        actor: Actor,
        person: PersonRef,
    ) -> Reply<'a, Sight> {
        let proof = if self.flaw == Flaw::TakesAnyProof {
            let first = command.proofs.first();
            first
                .map(fs_kernel_interfaces::object::Proven::proof)
                .ok_or_else(not_shown)
        } else {
            command.proof_for(param)
        };
        match proof {
            Ok(proof) => {
                let redeem = Redeem::new(proof.clone(), expected, actor, person);
                self.at(ProofSeat::Audience).redeem(redeem)
            }
            Err(no) => Box::pin(async move { Err(no) }),
        }
    }

    fn recorded_command(&self) -> Command {
        Command::new(kn("Note"), "Create", &ck("comment.create")).arg("context", "t1")
    }

    fn write_down(&self, command: Command) -> Pending<'_, WrittenDown> {
        Box::pin(async move {
            let mut kept = WrittenDown::default();
            kept.texts.push(format!("done: {}", command.what.command));
            if self.flaw == Flaw::WritesProofs {
                for proven in &command.proofs {
                    kept.texts.push(proven.proof().expose().to_owned());
                }
            }
            kept.replayable.push(if self.flaw == Flaw::ReplaysProofs {
                command
            } else {
                command.without_proofs()
            });
            kept
        })
    }
}
