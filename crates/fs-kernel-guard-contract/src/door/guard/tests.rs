//! The tests of the guard: the constructors, the validator and the three-valued answer.
//!
//! Pattern: Template Method (a fixed list of checks over small fake facts).

use fs_kernel_types::CheckedName;

use super::*;
use crate::ParticipantName;
use crate::door::{ActorId, GroupName};

fn leaf(base: PositiveRef) -> GuardTree {
    GuardTree::Leaf(base)
}

fn member(name: &str) -> PositiveRef {
    PositiveRef::MemberOf(GroupName::parse(name).expect("a group"))
}

struct Facts {
    actor: ActorId,
    human: Answer,
}

impl ActorFacts for Facts {
    fn actor(&self) -> &ActorId {
        &self.actor
    }

    fn holds(&self, _: Revision, base: &PositiveRef) -> Result<Answer, FactsFailure> {
        Ok(match base {
            PositiveRef::Human | PositiveRef::InPerson => self.human,
            _ => Answer::No,
        })
    }
}

fn facts(human: Answer) -> Facts {
    Facts {
        actor: ActorId::seat(
            ParticipantName::parse("ada").expect("a name"),
            crate::door::SeatKind::assumed(true),
        ),
        human,
    }
}

#[test]
fn the_shape_checks_refuse_what_cannot_pass_or_passes_all() {
    let empty = |t| Guard::new(t).expect_err("refused");
    assert_eq!(empty(GuardTree::And(vec![])), GuardProblem::EmptyList);
    assert_eq!(empty(GuardTree::Or(vec![])), GuardProblem::EmptyList);
    assert_eq!(
        empty(GuardTree::AtLeast { k: 1, of: vec![] }),
        GuardProblem::EmptyList
    );
    let two = || vec![leaf(PositiveRef::Human), leaf(member("x"))];
    assert_eq!(
        empty(GuardTree::AtLeast { k: 0, of: two() }),
        GuardProblem::ThresholdZero
    );
    assert_eq!(
        empty(GuardTree::AtLeast { k: 3, of: two() }),
        GuardProblem::ThresholdTooLarge
    );
    assert_eq!(
        empty(leaf(PositiveRef::Listed(vec![]))),
        GuardProblem::EmptyAllowList
    );
    assert!(Guard::new(GuardTree::AtLeast { k: 2, of: two() }).is_ok());
}

#[test]
fn every_branch_needs_a_positive_base() {
    assert!(!every_branch_positive(&GuardTree::Or(vec![
        leaf(PositiveRef::Human),
        leaf(PositiveRef::Listed(vec![])),
    ])));
    assert!(every_branch_positive(&leaf(PositiveRef::Human)));
}

#[test]
fn the_stored_form_refuses_every_connective_a_guard_lacks() {
    let human = || StoredTree::Leaf(StoredBase::Human);
    let bounds = GuardBounds::default();
    let cases = [
        (StoredTree::Not(Box::new(human())), Connective::Not),
        (StoredTree::Xor(vec![human(), human()]), Connective::Xor),
        (StoredTree::Nand(vec![human()]), Connective::Nand),
        (StoredTree::Nor(vec![human()]), Connective::Nor),
        (
            StoredTree::Implies(Box::new(human()), Box::new(human())),
            Connective::Implies,
        ),
        (StoredTree::DenyList(vec![]), Connective::DenyList),
    ];
    for (stored, which) in cases {
        let nested = StoredTree::And(vec![human(), stored]);
        assert_eq!(
            Guard::from_stored(&nested, &bounds),
            Err(GuardProblem::ForbiddenConnective(which))
        );
    }
    assert!(Guard::from_stored(&StoredTree::And(vec![human()]), &bounds).is_ok());
}

#[test]
fn the_bounds_hold_depth_and_size() {
    let mut deep = leaf(PositiveRef::Human);
    for _ in 0..DEPTH_PROBE {
        deep = GuardTree::And(vec![deep]);
    }
    assert_eq!(Guard::new(deep), Err(GuardProblem::TooDeep));
    let wide = GuardTree::Or(vec![leaf(PositiveRef::Human); 70]);
    assert_eq!(Guard::new(wide), Err(GuardProblem::TooLarge));
}

const DEPTH_PROBE: usize = 12;

#[test]
fn the_three_values_are_kleene_and_a_threshold_counts_open() {
    let rev = Revision::read(1);
    let and = Guard::new(GuardTree::And(vec![
        leaf(PositiveRef::Human),
        leaf(member("x")),
    ]))
    .expect("a guard");
    assert_eq!(and.judge(rev, &facts(Answer::Yes)), Ok(Answer::No));
    let or = Guard::new(GuardTree::Or(vec![
        leaf(PositiveRef::Human),
        leaf(member("x")),
    ]))
    .expect("a guard");
    assert_eq!(or.judge(rev, &facts(Answer::Yes)), Ok(Answer::Yes));
    assert_eq!(or.judge(rev, &facts(Answer::Open)), Ok(Answer::Open));
    let k = Guard::new(GuardTree::AtLeast {
        k: 2,
        of: vec![
            leaf(PositiveRef::Human),
            leaf(member("x")),
            leaf(member("y")),
        ],
    })
    .expect("a guard");
    assert_eq!(k.judge(rev, &facts(Answer::Yes)), Ok(Answer::No));
    assert_eq!(k.judge(rev, &facts(Answer::Open)), Ok(Answer::No));
    let listed = Guard::new(leaf(PositiveRef::Listed(vec![
        crate::door::ListedActor::seat(ParticipantName::parse("ada").expect("a name")),
    ])))
    .expect("a guard");
    assert_eq!(listed.judge(rev, &facts(Answer::No)), Ok(Answer::Yes));
}

#[test]
fn gaining_a_positive_fact_never_takes_a_pass_away() {
    let rev = Revision::read(1);
    let tree = GuardTree::Or(vec![
        GuardTree::And(vec![leaf(PositiveRef::Human), leaf(member("x"))]),
        leaf(member("y")),
    ]);
    let guard = Guard::new(tree).expect("a guard");
    let order = |a: Answer| match a {
        Answer::No => 0,
        Answer::Open => 1,
        Answer::Yes => 2,
    };
    let (no, open, yes) = (
        guard.judge(rev, &facts(Answer::No)).expect("read"),
        guard.judge(rev, &facts(Answer::Open)).expect("read"),
        guard.judge(rev, &facts(Answer::Yes)).expect("read"),
    );
    assert!(order(no) <= order(open) && order(open) <= order(yes));
}
