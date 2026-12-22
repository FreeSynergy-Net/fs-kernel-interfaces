//! A minimal table of proofs that keeps the rows - and, with one [`Flaw`], breaks exactly one thing.
//!
//! Pattern: Fake Object. NOT the real table (fs-rpc `Guarded`): counted proof texts, no random, a clock by hand.

use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::object::{CheckedName, KindName};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use fs_kernel_interfaces::module::{Actor, Applied, Page, PageQuery, Refusal};
use fs_kernel_interfaces::object::{
    Command, Dispatch, Keyed, Link, Node, Proof, ProofAsk, ProofSeat, Redeem, Reply, Sight,
    TreeAsk, not_shown,
};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::PersonRef;

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

/// What the fake does wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flaw {
    None,
    IgnoresPerson,
    OnePersonOnly,
    IgnoresActor,
    RunProves,
    RunRedeems,
    Reusable,
    Eternal,
    IgnoresRecord,
    IgnoresKind,
    IgnoresWord,
    BurnsForAnyone,
    NamelessIsAudience,
    FixedAudience,
    UnknownForgets,
    AsksEveryone,
    TellsUnseen,
    ShortcutForUnknown,
    NoCap,
    CapForAll,
    WritesProofs,
    ReplaysProofs,
    TakesAnyProof,
    SocketDiffers,
}

pub const CAP: usize = 3;
const LIFE: Duration = Duration::from_secs(5);
pub const AUDIENCE: &str = "net.fs.comment";
pub const BYSTANDER: &str = "net.fs.bystander";

pub fn asker() -> PersonRef {
    person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01")
}

pub fn other() -> PersonRef {
    person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e02")
}

struct Live {
    text: String,
    sight: Sight,
    audience: String,
    seat: ProofSeat,
    person: PersonRef,
    issued: Duration,
}

#[derive(Default)]
pub struct Table {
    live: Vec<Live>,
    pub now: Duration,
    issued: usize,
    pub door: Vec<String>,
}

/// One seat: the connection decides who it is.
#[derive(Clone)]
#[allow(clippy::struct_field_names)]
pub struct Seat {
    pub table: Rc<RefCell<Table>>,
    pub seat: ProofSeat,
    pub flaw: Flaw,
}

impl Seat {
    fn identity(&self) -> Option<&str> {
        match self.seat {
            ProofSeat::Audience | ProofSeat::RunAudience => Some(AUDIENCE),
            ProofSeat::Bystander => Some(BYSTANDER),
            ProofSeat::Nameless if self.flaw == Flaw::NamelessIsAudience => Some(AUDIENCE),
            _ => None,
        }
    }

    #[allow(clippy::result_large_err)]
    fn issue(&self, ask: &ProofAsk) -> Result<Proof, Refusal> {
        let who = match self.seat {
            ProofSeat::Asker => asker(),
            ProofSeat::OtherAsker => other(),
            ProofSeat::RunAsker if self.flaw == Flaw::RunProves => asker(),
            _ => return Err(Refusal::forbidden("no-proof-here")),
        };
        let unknown = Refusal::saying(&kinds::UNKNOWN_RECORD, "");
        let mut table = self.table.borrow_mut();
        if self.flaw == Flaw::ShortcutForUnknown && ask.sight().record() == "gone" {
            return Err(unknown);
        }
        table
            .door
            .extend(["profile", "budget", "rules"].map(String::from));
        if ask.sight().kind().as_str() != "Task" || !["t1", "t2"].contains(&ask.sight().record()) {
            if self.flaw == Flaw::TellsUnseen && ask.sight().record() == "secret" {
                return Err(Refusal::forbidden("not-yours"));
            }
            return Err(unknown);
        }
        let now = table.now;
        let mine = table
            .live
            .iter()
            .filter(|l| now.saturating_sub(l.issued) < LIFE)
            .filter(|l| self.flaw == Flaw::CapForAll || l.seat == self.seat)
            .count();
        if mine >= CAP && self.flaw != Flaw::NoCap {
            return Err(Refusal::saying(&kinds::TOO_MANY_PROOFS, ""));
        }
        table.issued += 1;
        let text = format!("fake-proof-{}", table.issued);
        let proof = Proof::new(&text).ok_or_else(not_shown)?;
        table.live.push(Live {
            text,
            sight: ask.sight().clone(),
            audience: ask.audience().to_owned(),
            seat: self.seat,
            person: if self.flaw == Flaw::OnePersonOnly {
                asker()
            } else {
                who
            },
            issued: now,
        });
        Ok(proof)
    }

    #[allow(clippy::result_large_err)]
    fn take(&self, redeem: &Redeem) -> Result<Sight, Refusal> {
        if self.seat == ProofSeat::RunAudience && self.flaw != Flaw::RunRedeems {
            return Err(not_shown());
        }
        let flaw = self.flaw;
        let mut table = self.table.borrow_mut();
        let now = table.now;
        let found = table
            .live
            .iter()
            .position(|l| l.text == redeem.proof().expose());
        let Some(at) = found else {
            if flaw == Flaw::UnknownForgets {
                table.live.clear();
            }
            return Err(not_shown());
        };
        let live = &table.live[at];
        let named = if flaw == Flaw::FixedAudience {
            AUDIENCE
        } else {
            live.audience.as_str()
        };
        if self.identity() != Some(named) {
            if flaw == Flaw::BurnsForAnyone {
                table.live.remove(at);
            }
            return Err(not_shown());
        }
        let (want, got) = (&live.sight, redeem.expected());
        let fits = (now.saturating_sub(live.issued) < LIFE || flaw == Flaw::Eternal)
            && (live.person == *redeem.person() || flaw == Flaw::IgnoresPerson)
            && (redeem.actor() == Actor::Person || flaw == Flaw::IgnoresActor)
            && (want.record() == got.record() || flaw == Flaw::IgnoresRecord)
            && (want.kind() == got.kind() || flaw == Flaw::IgnoresKind)
            && (want.word() == got.word() || flaw == Flaw::IgnoresWord);
        if !(fits && flaw == Flaw::Reusable) {
            table.live.remove(at);
        }
        if fits {
            Ok(redeem.expected().clone())
        } else {
            Err(not_shown())
        }
    }
}

#[allow(clippy::unnecessary_literal_bound)]
impl Keyed for Seat {
    fn key(&self) -> &str {
        "net.fs.planning"
    }
}

impl Dispatch for Seat {
    fn send(&self, _command: Command) -> Reply<'_, Applied> {
        Box::pin(async { Ok(Applied::default()) })
    }

    fn page<'a>(&'a self, _kind: &'a KindName, _query: PageQuery) -> Reply<'a, Page> {
        Box::pin(async { Ok(Page::default()) })
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        Box::pin(async move { Ok(Node::new(ask.kind.as_str(), &ask.root)) })
    }

    fn prove(&self, ask: ProofAsk) -> Reply<'_, Proof> {
        Box::pin(async move { self.issue(&ask) })
    }

    fn redeem(&self, redeem: Redeem) -> Reply<'_, Sight> {
        Box::pin(async move { self.take(&redeem) })
    }
}

impl Link for Seat {
    fn kinds(&self) -> Vec<KindName> {
        vec![kn("Task")]
    }
}
