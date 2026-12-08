//! Pattern: Specification - the rows about WHO and WHAT the owner compares. A mismatch also uses the proof up (rule 2).

use crate::module::Actor;
use crate::object::{Proof, Redeem};

use super::check::Probe;
use super::fixture::{Pending, ProofSeat};

/// A redeem from the audience that differs from the honest one in one thing: refused, and the proof is gone. A second,
/// honest proof shows that the refusal came from the difference.
async fn mismatch(probe: &mut Probe<'_>, differing: impl Fn(&Probe<'_>, &Proof) -> Redeem) {
    let (Some(control), Some(proof)) = (probe.issue().await, probe.issue().await) else {
        return;
    };
    let honest = probe.honest(&control);
    probe
        .shown(honest, "control: the honest redeem is shown")
        .await;
    let wrong = differing(probe, &proof);
    probe
        .refused(
            ProofSeat::Audience,
            wrong,
            "the differing redeem is not-shown",
        )
        .await;
    let after = probe.honest(&proof);
    probe
        .refused(
            ProofSeat::Audience,
            after,
            "the differing redeem used it up",
        )
        .await;
}

/// The honest redeem, stamped with the person who is not the asker's.
fn of_the_other_person(probe: &Probe<'_>, proof: &Proof) -> Redeem {
    let person = probe.world.scene().other_person.clone();
    Redeem::new(proof.clone(), probe.seen(), Actor::Person, person)
}

/// Also the other way round: the person compared is the one of the asking connection, not one fixed person.
pub(super) fn wrong_person<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        mismatch(probe, of_the_other_person).await;
        let theirs = probe.ask(ProofSeat::OtherAsker, probe.seen()).await;
        probe.check(theirs.is_ok(), "control: the other asker gets a proof");
        if let Ok(proof) = theirs {
            let redeem = of_the_other_person(probe, &proof);
            probe
                .shown(redeem, "the other asker's proof is for that person")
                .await;
        }
    })
}

pub(super) fn bot<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(mismatch(probe, |probe, proof| {
        let person = probe.world.scene().person.clone();
        Redeem::new(proof.clone(), probe.seen(), Actor::Bot, person)
    }))
}

pub(super) fn another_record<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(mismatch(probe, |probe, proof| {
        let scene = probe.world.scene();
        probe.expecting(proof, scene.kind.clone(), &scene.other_seen, "get")
    }))
}

pub(super) fn another_kind<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(mismatch(probe, |probe, proof| {
        let scene = probe.world.scene();
        probe.expecting(proof, scene.other_kind.clone(), &scene.seen, "get")
    }))
}

/// `Sight::new` refuses other words, a hostile redeemer does not ask it: so the kit builds the sight unchecked.
pub(super) fn another_word<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(mismatch(probe, |probe, proof| {
        let scene = probe.world.scene();
        probe.expecting(proof, scene.kind.clone(), &scene.seen, "delete")
    }))
}

pub(super) fn run_seat<'a>(probe: &'a mut Probe<'_>) -> Pending<'a, ()> {
    Box::pin(async move {
        let run = probe.ask(ProofSeat::RunAsker, probe.seen()).await;
        probe.check(run.is_err(), "a run seat gets no proof");
        let (Some(control), Some(proof)) = (probe.issue().await, probe.issue().await) else {
            return;
        };
        let honest = probe.honest(&control);
        probe
            .shown(honest, "control: the honest redeem is shown")
            .await;
        let redeem = probe.honest(&proof);
        probe
            .refused(ProofSeat::RunAudience, redeem, "a run seat redeems nothing")
            .await;
    })
}
