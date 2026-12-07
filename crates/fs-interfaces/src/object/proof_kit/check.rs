//! Pattern: Template Method - the report, the fixed list of rows and the small steps every row is written with.

use std::collections::BTreeSet;

use crate::module::{Actor, Refusal};
use crate::object::{Proof, ProofAsk, Redeem, Sight, not_shown};

use super::fixture::{LinkMode, Pending, ProofFixture, ProofSeat, ProofWorld};
use super::{rows_caller, rows_door, rows_life};

/// The rows, word for word and in the order of the head of `object::proof` (a test holds the two together).
pub const PROOF_ROWS: [&str; 16] = [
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

/// The rows run once in every link mode, in the order of [`PROOF_ROWS`]; the last name there is run by [`run_proofs`].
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

/// One thing a row did not get.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofFailure {
    /// The row, one of [`PROOF_ROWS`].
    pub row: &'static str,
    /// The link mode it ran in; `None` for the row about both.
    pub mode: Option<LinkMode>,
    /// What did not hold.
    pub what: &'static str,
}

/// What a run of [`run_proofs`] found.
#[derive(Debug, Default)]
pub struct ProofReport {
    /// What failed; empty = the implementation keeps the rows.
    pub failures: Vec<ProofFailure>,
    /// How many checks ran.
    pub checked: usize,
}

impl ProofReport {
    /// The names of the rows with a failure.
    #[must_use]
    pub fn failed_rows(&self) -> BTreeSet<&'static str> {
        self.failures.iter().map(|f| f.row).collect()
    }
}

/// One row in one world.
pub(super) struct Probe<'w> {
    pub(super) world: &'w dyn ProofWorld,
    report: &'w mut ProofReport,
    row: &'static str,
    mode: Option<LinkMode>,
}

impl Probe<'_> {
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
        Sight {
            kind: self.world.scene().kind.clone(),
            record: record.to_owned(),
            word: "get".to_owned(),
        }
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

    /// `redeem` over `seat` must be refused with exactly [`not_shown`].
    pub(super) async fn refused(&mut self, seat: ProofSeat, redeem: Redeem, what: &'static str) {
        let got = self.world.seat(seat).redeem(redeem).await;
        self.check(got == Err(not_shown()), what);
    }

    /// `redeem` by the audience must answer the sight it expects.
    pub(super) async fn shown(&mut self, redeem: Redeem, what: &'static str) {
        let expected = redeem.expected.clone();
        let got = self.world.seat(ProofSeat::Audience).redeem(redeem).await;
        self.check(got == Ok(expected), what);
    }
}

/// Run every row of `object::proof` against `fixture`, each in a fresh world per link mode.
pub async fn run_proofs(fixture: &dyn ProofFixture) -> ProofReport {
    let mut report = ProofReport::default();
    let modes = [LinkMode::Linked, LinkMode::Socket];
    for (row, name) in ROWS.iter().zip(PROOF_ROWS) {
        for mode in modes {
            if let Some(world) = fixture.open(mode).await {
                let mut probe = Probe {
                    world: world.as_ref(),
                    report: &mut report,
                    row: name,
                    mode: Some(mode),
                };
                row(&mut probe).await;
            }
        }
    }
    // "both link modes": there are two, and one short life of a proof reads the same in each.
    for mode in modes {
        let world = fixture.open(mode).await;
        report.checked += 1;
        let Some(world) = world else {
            report.failures.push(ProofFailure {
                row: PROOF_ROWS[15],
                mode: Some(mode),
                what: "the implementation has a link of this mode",
            });
            continue;
        };
        let mut probe = Probe {
            world: world.as_ref(),
            report: &mut report,
            row: PROOF_ROWS[15],
            mode: Some(mode),
        };
        rows_door::one_life(&mut probe).await;
    }
    report
}
