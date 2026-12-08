//! Pattern: Specification - the rows about the door, the routing, the receiving end, and both link modes.

use std::cell::Cell;
use std::rc::Rc;

use crate::module::{Actor, Applied, Page, PageQuery};
use crate::object::{CheckedName, KindName};
use crate::object::{
    Command, Dispatch, Keyed, Link, Node, Proof, ProofAsk, Redeem, Reply, Sight, TreeAsk, not_shown,
};

use super::check::Probe;
use super::fixture::{Pending, ProofSeat};

/// Pattern: Test Spy - a module that does not own the kind: it counts the redeems that reach it and says yes to all.
struct Stranger {
    key: String,
    kind: KindName,
    asked: Rc<Cell<usize>>,
}

impl Keyed for Stranger {
    fn key(&self) -> &str {
        &self.key
    }
}

impl Dispatch for Stranger {
    fn send(&self, _command: Command) -> Reply<'_, Applied> {
        Box::pin(async { Ok(Applied::default()) })
    }

    fn page<'a>(&'a self, _kind: &'a KindName, _query: PageQuery) -> Reply<'a, Page> {
        Box::pin(async { Ok(Page::default()) })
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        Box::pin(async move { Ok(Node::new(ask.kind.as_str(), &ask.root)) })
    }

    fn prove(&self, _ask: ProofAsk) -> Reply<'_, Proof> {
        Box::pin(async { Proof::new("kit-stranger-proof").ok_or_else(not_shown) })
    }

    fn redeem(&self, redeem: Redeem) -> Reply<'_, Sight> {
        self.asked.set(self.asked.get() + 1);
        Box::pin(async move { Ok(redeem.expected().clone()) })
    }
}

impl Link for Stranger {
    fn kinds(&self) -> Vec<KindName> {
        vec![self.kind.clone()]
    }
}

pub(super) fn foreign_provider<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        let Some(own) = probe.issue().await else {
            return;
        };
        let scene = probe.world.scene();
        let asked = Rc::new(Cell::new(0));
        let stranger = Stranger {
            key: scene.bystander.clone(),
            kind: scene.other_kind.clone(),
            asked: Rc::clone(&asked),
        };
        let forged = stranger.prove(ProofAsk::new(probe.seen(), &scene.audience));
        let Ok(forged) = forged.await else {
            return;
        };
        let Ok(route) = probe.world.route(Box::new(stranger)) else {
            probe.check(false, "control: the routing takes the stranger");
            return;
        };
        let refused = route.redeem(probe.honest(&forged)).await;
        probe.check(
            refused == Err(not_shown()),
            "a proof another provider made is not-shown",
        );
        let good = route.redeem(probe.honest(&own)).await;
        probe.check(
            good == Ok(probe.seen()),
            "control: the owner's proof is shown",
        );
        probe.check(asked.get() == 0, "the other provider was never asked");
        let scene = probe.world.scene();
        let theirs = probe.expecting(&forged, scene.other_kind.clone(), &scene.seen, "get");
        let _ = route.redeem(theirs).await;
        probe.check(asked.get() == 1, "control: for ITS kind it is asked");
    })
}

pub(super) fn unseen_like_unknown<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        if probe.issue().await.is_none() {
            return;
        }
        let scene = probe.world.scene();
        let (unseen, unknown) = (probe.sight(&scene.unseen), probe.sight(&scene.unknown));
        probe.world.take_door_steps();
        let hidden = probe.ask(ProofSeat::Asker, unseen).await;
        let hidden_steps = probe.world.take_door_steps();
        let missing = probe.ask(ProofSeat::Asker, unknown).await;
        let missing_steps = probe.world.take_door_steps();
        probe.check(
            hidden.is_err(),
            "no proof of an object the asker may not see",
        );
        probe.check(
            hidden.err() == missing.err(),
            "the two refusals are the same",
        );
        probe.check(!hidden_steps.is_empty(), "prove goes through the door");
        probe.check(hidden_steps == missing_steps, "through the same door steps");
    })
}

pub(super) fn written_down<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        let Some(proof) = probe.issue().await else {
            return;
        };
        let command = probe.world.recorded_command();
        let key = command.what.command.clone();
        let kept = probe
            .world
            .write_down(command.proving("context", proof.clone()))
            .await;
        probe.check(
            kept.texts.iter().any(|t| t.contains(&key)),
            "control: the command was written down",
        );
        probe.check(
            !kept.texts.iter().any(|t| t.contains(proof.expose())),
            "no stored text holds the proof",
        );
        probe.check(
            kept.replayable.iter().all(|c| c.proofs.is_empty()),
            "no command kept for a replay carries a proof",
        );
    })
}

pub(super) fn other_parameter<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        let (Some(a), Some(b)) = (probe.issue().await, probe.issue().await) else {
            return;
        };
        let person = probe.world.scene().person.clone();
        let base = probe.world.recorded_command();
        let wrong = base.clone().proving("kit-other", a.clone());
        let got = probe
            .world
            .receive(
                &wrong,
                "context",
                probe.seen(),
                Actor::Person,
                person.clone(),
            )
            .await;
        probe.check(
            got == Err(not_shown()),
            "the other parameter's proof is not taken",
        );
        let untouched = probe.honest(&a);
        probe.shown(untouched, "and it is not used up").await;
        let two = base
            .clone()
            .proving("context", b.clone())
            .proving("context", b.clone());
        let got = probe
            .world
            .receive(&two, "context", probe.seen(), Actor::Person, person.clone())
            .await;
        probe.check(got.is_err(), "two proofs for one parameter are refused");
        let right = base.proving("context", b);
        let got = probe
            .world
            .receive(&right, "context", probe.seen(), Actor::Person, person)
            .await;
        probe.check(
            got == Ok(probe.seen()),
            "control: the parameter's own proof, not used up before, is shown",
        );
    })
}

/// One short life of a proof: given, refused to a bystander, shown once, gone.
pub(super) async fn one_life(probe: &mut Probe<'_>) {
    let Some(proof) = probe.issue().await else {
        return;
    };
    let other = probe.honest(&proof);
    probe
        .refused(ProofSeat::Bystander, other, "another module is refused")
        .await;
    let own = probe.honest(&proof);
    probe.shown(own, "the audience is answered").await;
    let again = probe.honest(&proof);
    probe.refused(ProofSeat::Audience, again, "once only").await;
}
