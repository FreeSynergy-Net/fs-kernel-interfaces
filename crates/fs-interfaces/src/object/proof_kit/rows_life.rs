//! Pattern: Specification - the rows about how long a proof lives, who may use it up, and how many there are.

use crate::object::{Proof, ProofAsk};

use super::check::Probe;
use super::fixture::{OLD, Pending, ProofSeat};

pub(super) fn used_twice<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        let Some(proof) = probe.issue().await else {
            return;
        };
        let first = probe.honest(&proof);
        probe
            .shown(first, "control: the first redeem is shown")
            .await;
        let second = probe.honest(&proof);
        probe
            .refused(
                ProofSeat::Audience,
                second,
                "the second redeem is not-shown",
            )
            .await;
    })
}

pub(super) fn too_old<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        let (Some(young), Some(old)) = (probe.issue().await, probe.issue().await) else {
            return;
        };
        let at_once = probe.honest(&young);
        probe.shown(at_once, "control: at once it is shown").await;
        probe.world.pass_time(OLD).await;
        let late = probe.honest(&old);
        probe
            .refused(ProofSeat::Audience, late, "an old proof is not-shown")
            .await;
    })
}

pub(super) fn non_audience<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        let Some(proof) = probe.issue().await else {
            return;
        };
        let other = probe.honest(&proof);
        probe
            .refused(ProofSeat::Bystander, other, "another module is refused")
            .await;
        let nameless = probe.honest(&proof);
        probe
            .refused(ProofSeat::Nameless, nameless, "no identity is refused")
            .await;
        let own = probe.honest(&proof);
        probe.shown(own, "the audience can still redeem it").await;
        meant_for_the_bystander(probe).await;
    })
}

/// The audience is the one NAMED when the proof was asked, not one fixed module.
async fn meant_for_the_bystander(probe: &mut Probe<'_>) {
    let ask = ProofAsk::new(probe.seen(), &probe.world.scene().bystander);
    let given = probe.world.seat(ProofSeat::Asker).prove(ask).await;
    probe.check(
        given.is_ok(),
        "control: a proof for the other module is given",
    );
    let Ok(proof) = given else {
        return;
    };
    let wrong = probe.honest(&proof);
    probe
        .refused(ProofSeat::Audience, wrong, "it is not for the first module")
        .await;
    let redeem = probe.honest(&proof);
    let got = probe.world.seat(ProofSeat::Bystander).redeem(redeem).await;
    probe.check(got == Ok(probe.seen()), "the named module redeems it");
}

/// As many proofs as the cap allows; fewer than that is a failure.
async fn fill(probe: &mut Probe<'_>) -> Vec<Proof> {
    let cap = probe.world.scene().cap;
    probe.check(
        (1..=1024).contains(&cap),
        "the cap is a number from 1 to 1024",
    );
    let mut held = Vec::new();
    for _ in 0..cap.min(1024) {
        match probe.ask(ProofSeat::Asker, probe.seen()).await {
            Ok(proof) => held.push(proof),
            Err(_) => break,
        }
    }
    probe.check(held.len() == cap, "control: up to the cap proofs are given");
    held
}

pub(super) fn unknown_proof<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        let held = fill(probe).await;
        let Some(stranger) = Proof::new("kit-a-proof-nobody-issued") else {
            return;
        };
        for seat in [ProofSeat::Audience, ProofSeat::Bystander] {
            let redeem = probe.honest(&stranger);
            probe
                .refused(seat, redeem, "an unknown proof is not-shown")
                .await;
        }
        let more = probe.ask(ProofSeat::Asker, probe.seen()).await;
        probe.check(more.is_err(), "it freed no place under the cap");
        for proof in held {
            let redeem = probe.honest(&proof);
            probe.shown(redeem, "every live proof is still good").await;
        }
    })
}

pub(super) fn cap<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        let held = fill(probe).await;
        let over = probe.ask(ProofSeat::Asker, probe.seen()).await;
        probe.check(over.is_err(), "one over the cap is refused");
        let other = probe.ask(ProofSeat::OtherAsker, probe.seen()).await;
        probe.check(other.is_ok(), "the cap of one asker does not stop another");
        if let Some(first) = held.first() {
            let redeem = probe.honest(first);
            probe
                .shown(redeem, "control: one of them is redeemed")
                .await;
            let again = probe.ask(ProofSeat::Asker, probe.seen()).await;
            probe.check(again.is_ok(), "a used up proof is not live any more");
        }
        probe.world.pass_time(OLD).await;
        let later = probe.ask(ProofSeat::Asker, probe.seen()).await;
        probe.check(later.is_ok(), "an old proof is not live any more");
    })
}
