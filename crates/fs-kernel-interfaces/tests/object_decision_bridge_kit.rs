//! The conformance kit of the decision standard over judged `All`, `Any` and `Not` of conditions.

mod decision_bridge;

use decision_bridge::{
    Built, Found, Part, Reads, Shape, World, all, any, not, now, waiting, world,
};
use fs_kernel_interfaces::decision::Ruling;
use fs_kernel_interfaces::decision::kit::{Case, DecisionSuite, Fixture, Options, run};
use fs_kernel_interfaces::object::{ConditionAsk, Fulfilled, Judged, Unfulfilled};
use fs_kernel_types::Utc;

fn two_reads() -> Vec<Part> {
    vec![Box::new(Reads), Box::new(Reads)]
}

type Reading = Judged<Built<fn() -> Vec<Part>>>;

struct Bench<'w> {
    rule: Reading,
    cases: Vec<Case<ConditionAsk<'w>, Fulfilled, Unfulfilled>>,
    unreadable: ConditionAsk<'w>,
    worlds: [&'w World; 4],
}

impl<'w> Fixture for Bench<'w> {
    type Given = ConditionAsk<'w>;
    type Yes = Fulfilled;
    type No = Unfulfilled;
    type Rule = Reading;

    fn rule(&self) -> &Reading {
        &self.rule
    }

    fn cases(&self) -> &[Case<ConditionAsk<'w>, Fulfilled, Unfulfilled>] {
        &self.cases
    }

    fn unreadable(&self) -> Option<&ConditionAsk<'w>> {
        Some(&self.unreadable)
    }

    fn writes(&self) -> usize {
        self.worlds.iter().map(|w| w.written.get()).sum()
    }
}

#[test]
fn the_kit_holds_for_judged_all_any_and_not_of_conditions() {
    let (holds, fails, unknown, refused) = (
        world(Found::Total(1)),
        world(Found::Total(0)),
        world(Found::NoTotal),
        world(Found::Refused),
    );
    let at = Utc::from_millis(0);
    let ask = |w| ConditionAsk::new(w, at);
    let yes = || Ruling::Yes(Fulfilled);
    let no = || Ruling::No(Unfulfilled);
    let shapes: [(Shape, bool); 3] = [(all, false), (any, false), (not, true)];
    for (shape, turned) in shapes {
        let (on_holds, on_fails) = if turned { (no(), yes()) } else { (yes(), no()) };
        let mut bench = Bench {
            rule: Judged(Built(shape, two_reads as fn() -> Vec<Part>)),
            cases: vec![
                Case {
                    given: ask(&holds),
                    promised: on_holds,
                },
                Case {
                    given: ask(&fails),
                    promised: on_fails,
                },
                Case {
                    given: ask(&unknown),
                    promised: waiting(),
                },
            ],
            unreadable: ask(&refused),
            worlds: [&holds, &fails, &unknown, &refused],
        };
        let report = now(run(&DecisionSuite, &mut bench, &Options::default()));
        assert!(report.failures.is_empty(), "{:?}", report.failures);
        assert_eq!(report.skipped.len(), 0);
        assert_eq!(report.checked, 10);
    }
}
