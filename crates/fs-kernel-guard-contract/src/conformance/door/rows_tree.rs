//! The rows about the guard type: what can be written, what is refused at make time and at load.
//!
//! Pattern: Template Method (a fixed list of checks, each one ensured on the report).

use crate::door::{
    Connective, Guard, GuardBounds, GuardProblem, GuardTree, PositiveRef, StoredActor, StoredBase,
    StoredTree,
};

use super::drive::{Checks, Drive};
use super::fakes::{FakeFacts, FakeRegistry};
use super::helpers::{active, entry, human, member, name, step, target};
use crate::door::{
    BindingLevel, DEFAULT_MAX_LISTED, GuardBody, GuardFamily, GuardRef, RefusalCode,
};

fn stored_human() -> StoredTree {
    StoredTree::Leaf(StoredBase::Human)
}

fn loads(stored: &StoredTree) -> Result<Guard, GuardProblem> {
    Guard::from_stored(stored, &GuardBounds::default())
}

/// Rows 1 to 5 and 12.
pub fn run(report: &mut Checks, drive: &dyn Drive) {
    not_cannot_be_written(report);
    stored_edited(report, drive);
    other_connectives(report);
    thresholds(report);
    empty_lists(report);
    bounded(report, drive);
}

fn not_cannot_be_written(report: &mut Checks) {
    // `Human AND NOT blocked` and `Human OR NOT blocked`: the closed GuardTree has no node for NOT, so only the stored form
    // can even hold them, and it is refused at load.
    let blocked = || StoredTree::Leaf(StoredBase::Listed(vec![StoredActor::seat("blocked")]));
    let and_not = StoredTree::And(vec![stored_human(), StoredTree::Not(Box::new(blocked()))]);
    let or_not = StoredTree::Or(vec![stored_human(), StoredTree::Not(Box::new(blocked()))]);
    let rule = "door 1: a stored guard with a NOT node is refused at load";
    report.ensure(
        loads(&and_not) == Err(GuardProblem::ForbiddenConnective(Connective::Not)),
        rule,
    );
    report.ensure(
        loads(&or_not) == Err(GuardProblem::ForbiddenConnective(Connective::Not)),
        rule,
    );
    let top = StoredTree::Not(Box::new(stored_human()));
    report.ensure(
        loads(&top).is_err(),
        "door 1: a bare NOT is refused at load",
    );
    let positive = GuardTree::And(vec![human(), active("x")]);
    report.ensure(
        Guard::new(positive).is_ok(),
        "door 4: `Human AND Active member of X` is accepted",
    );
}

fn stored_edited(report: &mut Checks, drive: &dyn Drive) {
    // A stored guard edited outside the editor to contain a NOT refuses its target.
    let edited = StoredTree::And(vec![
        stored_human(),
        StoredTree::Not(Box::new(stored_human())),
    ]);
    let registry = FakeRegistry::at(1, vec![super::helpers::stored("edited", edited)]);
    let facts = FakeFacts::human(name("ada"));
    let got = drive.run(
        &step(&["ada"]),
        &registry,
        &facts,
        &registry.mark(),
        &target(),
    );
    let rule = "door 2: a stored guard edited to contain NOT refuses its target";
    report.ensure(
        matches!(&got, Err(r) if r.refusal_code() == RefusalCode::GuardMalformed),
        rule,
    );
    report.ensure(
        matches!(&got, Err(r) if r.by().instance().to_string() == "edited"),
        "door 2: the refusal names the broken guard",
    );
}

fn other_connectives(report: &mut Checks) {
    let h = || Box::new(stored_human());
    let cases = [
        (
            StoredTree::Xor(vec![stored_human(), stored_human()]),
            Connective::Xor,
        ),
        (StoredTree::Nand(vec![stored_human()]), Connective::Nand),
        (StoredTree::Nor(vec![stored_human()]), Connective::Nor),
        (StoredTree::Implies(h(), h()), Connective::Implies),
        (
            StoredTree::DenyList(vec![StoredActor::seat("blocked")]),
            Connective::DenyList,
        ),
    ];
    for (stored, which) in cases {
        let rule = format!("door 3: {which:?} is refused at load (it cannot be built either)");
        report.ensure(
            loads(&stored) == Err(GuardProblem::ForbiddenConnective(which)),
            &rule,
        );
    }
}

fn thresholds(report: &mut Checks) {
    let three = || vec![human(), member("x"), member("y")];
    let at_least = |k, of| Guard::new(GuardTree::AtLeast { k, of });
    report.ensure(
        at_least(0, three()) == Err(GuardProblem::ThresholdZero),
        "door 4: k = 0 is refused (it would pass everybody)",
    );
    report.ensure(
        at_least(4, three()) == Err(GuardProblem::ThresholdTooLarge),
        "door 4: k > n is refused (it could never pass)",
    );
    report.ensure(
        at_least(2, three()).is_ok(),
        "door 4: 2 of {Human, Member X, Member Y} is accepted",
    );
}

fn empty_lists(report: &mut Checks) {
    let rule = "door 5: an empty allow-list refuses (nobody passes, never `no list = all`)";
    report.ensure(
        Guard::new(GuardTree::Leaf(PositiveRef::Listed(vec![])))
            == Err(GuardProblem::EmptyAllowList),
        rule,
    );
    report.ensure(
        Guard::new(GuardTree::And(vec![])) == Err(GuardProblem::EmptyList),
        "door 5: an empty AND is refused",
    );
    report.ensure(
        Guard::new(GuardTree::Or(vec![])) == Err(GuardProblem::EmptyList),
        "door 5: an empty OR is refused",
    );
}

fn bounded(report: &mut Checks, drive: &dyn Drive) {
    let mut deep = human();
    for _ in 0..40 {
        deep = GuardTree::And(vec![deep]);
    }
    report.ensure(
        Guard::new(deep) == Err(GuardProblem::TooDeep),
        "door 12: an over-deep tree is refused",
    );
    let wide = GuardTree::Or(vec![human(); 200]);
    report.ensure(
        Guard::new(wide) == Err(GuardProblem::TooLarge),
        "door 12: an over-large tree is refused",
    );
    let mut stored = stored_human();
    for _ in 0..40 {
        stored = StoredTree::And(vec![stored]);
    }
    report.ensure(
        loads(&stored) == Err(GuardProblem::TooDeep),
        "door 12: an over-deep stored tree is refused at load",
    );
    // K2: the stored tree is bounded WHILE it is converted: a huge list is refused before it is built.
    let huge = StoredTree::And(vec![stored_human(); 100_000]);
    report.ensure(
        loads(&huge) == Err(GuardProblem::TooLarge),
        "door 12: a huge stored list is refused while it is converted",
    );
    // The length of an allow-list is bounded data.
    let who = |n: usize| (0..n).map(|i| entry(&format!("p{i}"))).collect::<Vec<_>>();
    let long = who(DEFAULT_MAX_LISTED + 1);
    report.ensure(
        Guard::new(GuardTree::Leaf(PositiveRef::Listed(long.clone())))
            == Err(GuardProblem::ListTooLong),
        "door 12: an over-long allow-list is refused at make time",
    );
    report.ensure(
        loads(&StoredTree::Leaf(StoredBase::Listed(
            (0..=DEFAULT_MAX_LISTED)
                .map(|i| StoredActor::seat(&format!("p{i}")))
                .collect(),
        ))) == Err(GuardProblem::ListTooLong),
        "door 12: an over-long allow-list is refused at load",
    );
    report.ensure(
        Guard::new(GuardTree::Leaf(PositiveRef::Listed(who(
            DEFAULT_MAX_LISTED,
        ))))
        .is_ok(),
        "door 12: an allow-list at the bound is accepted",
    );
    // K3: a guard a registry hands over is re-checked with the evaluator's bounds.
    let wide = GuardBounds::new(8, 500).expect("bounds");
    let big =
        Guard::bounded(GuardTree::Or(vec![human(); 100]), &wide).expect("fits the wide bounds");
    let registry = FakeRegistry::at(
        1,
        vec![GuardRef::new(
            super::helpers::operator("guard.actors", "big"),
            GuardFamily::Actors,
            BindingLevel::Kind,
            GuardBody::Tree(big),
        )],
    );
    let facts = FakeFacts::human(name("ada"));
    let got = drive.run(
        &step(&["ada"]),
        &registry,
        &facts,
        &registry.mark(),
        &target(),
    );
    report.ensure(
        matches!(&got, Err(r) if r.refusal_code() == RefusalCode::GuardMalformed),
        "door 12: a tree over the evaluator's bound from the registry refuses",
    );
}
