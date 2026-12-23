//! Pattern: Template Method - the fixed list of rows, their run and the small steps every row is written with.

use crate::module::{Actor, Refusal};
use crate::object::{KindName, Proof, ProofAsk, Redeem, Sight, not_shown};

use super::fixture::{LinkMode, Pending, ProofFixture, ProofSeat, ProofWorld, SocketSide};
use super::report::{NO_SOCKET, ProofFailure, ProofReport, ProofSkip};
use super::{rows_caller, rows_door, rows_life};

/// The rows, word for word and in the order of the head of `object::proof` (a test holds the two together).
pub const PROOF_ROWS: &[&str] = &[
    "wrong person",
    "a bot with a person's proof",
    "a run seat refused (prove and redeem)",
    "used twice",
    "too old",
    "another record",
    "another kind",
    "another word",
    "a redeem from a non-audience does NOT use it up",
    "an unknown proof changes nothing",
    "a provider that does not own the kind is never asked",
    "an unseen object answers like an unknown one (same door, same path, also in timing class)",
    "the cap of live proofs",
    "a stored or replayed command carries no proof",
    "the proof of another parameter is not taken",
    "both link modes",
];

type Row = for<'a> fn(&'a mut Probe<'_>) -> Pending<'a, ()>;

/// The rows run once in every link mode the fixture has, in the order of [`PROOF_ROWS`]; the last name there is run by [`run_proofs`].
const ROWS: [Row; 15] = [
    rows_caller::wrong_person,
    rows_caller::bot,
    rows_caller::run_seat,
    rows_life::used_twice,
    rows_life::too_old,
    rows_caller::another_record,
    rows_caller::another_kind,
    rows_caller::another_word,
    rows_life::non_audience,
    rows_life::unknown_proof,
    rows_door::foreign_provider,
    rows_door::unseen_like_unknown,
    rows_life::cap,
    rows_door::written_down,
    rows_door::other_parameter,
];

/// One row in one world.
pub(super) struct Probe<'w> {
    pub(super) world: &'w dyn ProofWorld,
    report: &'w mut ProofReport,
    row: &'static str,
    mode: Option<LinkMode>,
}

impl<'w> Probe<'w> {
    fn new(
        world: &'w dyn ProofWorld,
        report: &'w mut ProofReport,
        row: &'static str,
        mode: LinkMode,
    ) -> Self {
        Self {
            world,
            report,
            row,
            mode: Some(mode),
        }
    }

    pub(super) fn check(&mut self, holds: bool, what: &'static str) {
        self.report.checked += 1;
        if !holds {
            self.report.failures.push(ProofFailure {
                row: self.row,
                mode: self.mode,
                what,
            });
        }
    }

    /// The sight of [`ProofScene::seen`](super::ProofScene::seen), or of another record of the kind.
    pub(super) fn sight(&self, record: &str) -> Sight {
        Sight::unchecked(self.world.scene().kind.clone(), record, "get")
    }

    pub(super) fn seen(&self) -> Sight {
        self.sight(&self.world.scene().seen)
    }

    #[allow(clippy::result_large_err)]
    pub(super) async fn ask(&self, seat: ProofSeat, sight: Sight) -> Result<Proof, Refusal> {
        let ask = ProofAsk::new(sight, &self.world.scene().audience);
        self.world.seat(seat).prove(ask).await
    }

    /// A proof of the seen record for the asker. A refusal here is a failure of the row (nothing is vacuously green).
    pub(super) async fn issue(&mut self) -> Option<Proof> {
        let got = self.ask(ProofSeat::Asker, self.seen()).await.ok();
        self.check(got.is_some(), "control: the asker gets a proof");
        got
    }

    /// The honest redeem of `proof`: the seen record, a person, the asker's person.
    pub(super) fn honest(&self, proof: &Proof) -> Redeem {
        let person = self.world.scene().person.clone();
        Redeem::new(proof.clone(), self.seen(), Actor::Person, person)
    }

    /// The honest redeem of `proof`, but expecting this object and word (a hostile redeemer: nothing is checked).
    pub(super) fn expecting(
        &self,
        proof: &Proof,
        kind: KindName,
        record: &str,
        word: &str,
    ) -> Redeem {
        let person = self.world.scene().person.clone();
        let sight = Sight::unchecked(kind, record, word);
        Redeem::new(proof.clone(), sight, Actor::Person, person)
    }

    /// `redeem` over `seat` must be refused with exactly [`not_shown`].
    pub(super) async fn refused(&mut self, seat: ProofSeat, redeem: Redeem, what: &'static str) {
        let got = self.world.seat(seat).redeem(redeem).await;
        self.check(got == Err(not_shown()), what);
    }

    /// `redeem` by the audience must answer the sight it expects.
    pub(super) async fn shown(&mut self, redeem: Redeem, what: &'static str) {
        let expected = redeem.expected().clone();
        let got = self.world.seat(ProofSeat::Audience).redeem(redeem).await;
        self.check(got == Ok(expected), what);
    }
}

/// Run every row of `object::proof` against `fixture`, each in a fresh world per link mode. Without a socket world
/// ([`SocketSide::NoneUntilOe2`]) the rows run linked only, and the row "both link modes" is reported as skipped.
pub async fn run_proofs(fixture: &dyn ProofFixture) -> ProofReport {
    let mut report = ProofReport::default();
    // Asked ONCE: a fixture cannot have a socket world for one row and none for the next.
    let socket = match fixture.socket() {
        SocketSide::Worlds(worlds) => Some(worlds),
        SocketSide::NoneUntilOe2 => None,
    };
    for (row, name) in ROWS.iter().zip(PROOF_ROWS.iter().copied()) {
        let linked = fixture.linked().await;
        row(&mut Probe::new(
            linked.as_ref(),
            &mut report,
            name,
            LinkMode::Linked,
        ))
        .await;
        if let Some(worlds) = socket {
            let world = worlds.open().await;
            row(&mut Probe::new(
                world.as_ref(),
                &mut report,
                name,
                LinkMode::Socket,
            ))
            .await;
        }
    }
    // "both link modes": one short life of a proof reads the same in each. With one mode there is nothing to compare.
    let both = PROOF_ROWS[15];
    let Some(worlds) = socket else {
        report.skipped.push(ProofSkip {
            row: both,
            why: NO_SOCKET,
        });
        return report;
    };
    let linked = fixture.linked().await;
    rows_door::one_life(&mut Probe::new(
        linked.as_ref(),
        &mut report,
        both,
        LinkMode::Linked,
    ))
    .await;
    let world = worlds.open().await;
    rows_door::one_life(&mut Probe::new(
        world.as_ref(),
        &mut report,
        both,
        LinkMode::Socket,
    ))
    .await;
    report
}
