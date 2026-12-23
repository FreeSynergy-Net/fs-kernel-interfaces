//! `object::run_proofs`: the reference fake keeps every row, and every row can fail (counter-proof, one flaw each).

#[path = "proof_kit/fake.rs"]
mod fake;
#[path = "proof_kit/world.rs"]
mod world;

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_kernel_interfaces::object::{LINKED, LinkMode, PROCESS};
use fs_kernel_interfaces::object::{
    NO_SOCKET, PROOF_ROWS, ProofFixture, ProofReport, ProofSkip, run_proofs,
};

use self::fake::Flaw;
use self::world::{Fake, LinkedOnly};

fn run(flaw: Flaw) -> ProofReport {
    report_of(&Fake(flaw))
}

fn report_of(fixture: &dyn ProofFixture) -> ProofReport {
    let mut future = pin!(run_proofs(fixture));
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
    assert_eq!(
        report.skipped,
        [],
        "a fixture with a socket world skips nothing"
    );
    assert_eq!(report.passed_rows().len(), PROOF_ROWS.len());
}

#[test]
fn without_a_socket_world_one_row_is_skipped_by_name() {
    let report = report_of(&LinkedOnly(Flaw::None));
    let both = PROOF_ROWS[15];
    assert_eq!(report.failures, []);
    assert_eq!(
        report.skipped,
        [ProofSkip {
            row: both,
            why: NO_SOCKET
        }]
    );
    assert_eq!(NO_SOCKET, "not run: no socket world, comes with OE-2");
    assert!(!report.passed_rows().contains(both), "never green");
    assert!(!report.failed_rows().contains(both), "never red");
    assert_eq!(report.passed_rows().len(), PROOF_ROWS.len() - 1);
    let shown = report.to_string();
    assert!(
        shown.contains(&format!("SKIPPED  {both}: {NO_SOCKET}\n")),
        "{shown}"
    );
    assert!(report.checked < run(Flaw::None).checked);
}

#[test]
fn the_skip_hides_no_failure_of_the_linked_half() {
    for (flaw, rows) in RED {
        let report = report_of(&LinkedOnly(flaw));
        // a flaw that lives in the socket alone is not there without one; row 16 is skipped, never red
        let want: std::collections::BTreeSet<&str> = rows
            .iter()
            .filter(|n| flaw != Flaw::SocketDiffers && **n != 16)
            .map(|n| PROOF_ROWS[n - 1])
            .collect();
        assert_eq!(report.failed_rows(), want, "{flaw:?}");
        assert_eq!(report.skipped.len(), 1, "{flaw:?}");
    }
}

/// Each flaw and the rows it turns red, by number (1 = "wrong person" ... 16 = "both link modes").
const RED: [(Flaw, &[usize]); 23] = [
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

#[test]
fn the_link_modes_have_the_words_of_the_link_plan() {
    assert_eq!(LinkMode::Linked.way(), LINKED);
    assert_eq!(LinkMode::Socket.way(), PROCESS);
}
