//! `object::run_proofs`: the reference fake keeps every row, and every row can fail (counter-proof, one flaw each).

#[path = "proof_kit/fake.rs"]
mod fake;
#[path = "proof_kit/world.rs"]
mod world;

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_interfaces::object::{PROOF_ROWS, ProofReport, run_proofs};

use self::fake::Flaw;
use self::world::Fake;

fn run(flaw: Flaw) -> ProofReport {
    let fixture = Fake(flaw);
    let mut future = pin!(run_proofs(&fixture));
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(report) => report,
        Poll::Pending => panic!("a test future waited"),
    }
}

#[test]
fn the_rows_are_the_rows_of_the_contract() {
    let head: Vec<&str> = include_str!("../src/object/proof.rs")
        .lines()
        .map_while(|line| line.strip_prefix("//!"))
        .map(str::trim)
        .collect();
    let head = head.join(" ");
    let (_, list) = head
        .split_once("declares this port stable before): ")
        .unwrap();
    let named: Vec<&str> = list.trim_end_matches('.').split(" · ").collect();
    assert_eq!(named, PROOF_ROWS);
}

#[test]
fn the_reference_fake_keeps_every_row() {
    let report = run(Flaw::None);
    assert_eq!(report.failures, [], "{} checks", report.checked);
    assert!(report.checked > 100, "{}", report.checked);
}

/// Each flaw and the rows it turns red, by number (1 = "wrong person" ... 16 = "both link modes").
const RED: [(Flaw, &[usize]); 24] = [
    (Flaw::IgnoresPerson, &[1]),
    (Flaw::OnePersonOnly, &[1]),
    (Flaw::IgnoresActor, &[2]),
    (Flaw::RunProves, &[3]),
    (Flaw::RunRedeems, &[3]),
    (Flaw::Reusable, &[4, 13, 16]),
    (Flaw::Eternal, &[5]),
    (Flaw::IgnoresRecord, &[6]),
    (Flaw::IgnoresKind, &[7]),
    (Flaw::IgnoresWord, &[8]),
    (Flaw::BurnsForAnyone, &[9, 16]),
    (Flaw::NamelessIsAudience, &[9]),
    (Flaw::FixedAudience, &[9]),
    (Flaw::UnknownForgets, &[10, 11]),
    (Flaw::AsksEveryone, &[11]),
    (Flaw::TellsUnseen, &[12]),
    (Flaw::ShortcutForUnknown, &[12]),
    (Flaw::NoCap, &[10, 13]),
    (Flaw::CapForAll, &[13]),
    (Flaw::WritesProofs, &[14]),
    (Flaw::ReplaysProofs, &[14]),
    (Flaw::TakesAnyProof, &[15]),
    (Flaw::NoSocket, &[16]),
    (Flaw::SocketDiffers, &[4, 13, 16]),
];

#[test]
fn every_row_can_fail() {
    let mut covered = std::collections::BTreeSet::new();
    for (flaw, rows) in RED {
        let want: std::collections::BTreeSet<&str> =
            rows.iter().map(|n| PROOF_ROWS[n - 1]).collect();
        let report = run(flaw);
        assert_eq!(
            report.failed_rows(),
            want,
            "{flaw:?}: {:?}",
            report.failures
        );
        covered.extend(rows.iter().copied());
    }
    assert_eq!(covered.len(), PROOF_ROWS.len(), "a row no flaw turns red");
}
