//! Mutants of the fake: an engine with ONE rule broken must make the conformance rules red.
//!
//! Pattern: Decorator (a stage around the fake that breaks one thing) + Strategy (each mutant is a `Fault`).
//! Red when the rules stop noticing a broken rule.
use fs_kernel_fixture_kit::Supported;
use fs_kernel_interfaces::module::{Refusal, kinds};
use fs_kernel_interfaces::object::Node;
use fs_kernel_scene_stage::conformance::{ConformanceFixture, run_conformance};
use fs_kernel_scene_stage::fake::FakeStageFixture;
use fs_kernel_scene_stage::{Anchor, SceneChange, Signal, Stage};

/// The ways to break an engine.
#[derive(Clone, Copy, Debug)]
enum Fault {
    None,
    AcceptUnsupported,
    AcceptInvalid,
    PartialShow,
    PutAnywhere,
    RemoveMissingIsFine,
    BatchReversed,
    BatchContinues,
    SignalsLost,
    SignalsRepeated,
    SignalsNewestFirst,
    GhostAnchor,
    NanAnchor,
}

struct Mutant {
    inner: Box<dyn Stage>,
    fault: Fault,
    last: Vec<Signal>,
}

impl Stage for Mutant {
    fn show(&mut self, scene: &Node) -> Result<(), Refusal> {
        match (self.fault, self.inner.show(scene)) {
            (Fault::AcceptUnsupported, Err(r)) if r.is(kinds::UNSUPPORTED) => Ok(()),
            (Fault::AcceptInvalid, Err(r)) if r.is(kinds::INVALID) => Ok(()),
            (Fault::PartialShow, Err(r)) => {
                let mut bare = scene.clone();
                bare.children.clear();
                self.inner.show(&bare)?;
                Err(r)
            }
            (_, other) => other,
        }
    }

    fn change(&mut self, changes: &[SceneChange]) -> Result<(), Refusal> {
        match self.fault {
            Fault::PutAnywhere => match self.inner.change(changes) {
                Err(r)
                    if r.is(kinds::NOT_FOUND) && matches!(changes, [SceneChange::Put { .. }]) =>
                {
                    Ok(())
                }
                other => other,
            },
            Fault::RemoveMissingIsFine => match self.inner.change(changes) {
                Err(r)
                    if r.is(kinds::NOT_FOUND)
                        && matches!(changes, [SceneChange::Remove { .. }]) =>
                {
                    Ok(())
                }
                other => other,
            },
            Fault::BatchReversed => {
                let mut c = changes.to_vec();
                c.reverse();
                self.inner.change(&c)
            }
            Fault::BatchContinues => {
                let mut first = Ok(());
                for one in changes {
                    let r = self.inner.change(std::slice::from_ref(one));
                    if first.is_ok() {
                        first = r;
                    }
                }
                first
            }
            _ => self.inner.change(changes),
        }
    }

    fn signals(&mut self) -> Vec<Signal> {
        let mut page = self.inner.signals();
        match self.fault {
            Fault::SignalsLost => while !self.inner.signals().is_empty() {},
            Fault::SignalsRepeated => {
                if page.is_empty() {
                    page.clone_from(&self.last);
                } else {
                    self.last.clone_from(&page);
                }
            }
            Fault::SignalsNewestFirst => page.reverse(),
            _ => {}
        }
        page
    }

    fn anchors(&mut self) -> Vec<Anchor> {
        let mut a = self.inner.anchors();
        match self.fault {
            Fault::GhostAnchor => a.push(Anchor {
                node: "zzconf-ghost".into(),
                x: 0.0,
                y: 0.0,
                distance: 1.0,
                in_sight: true,
            }),
            Fault::NanAnchor => a.iter_mut().for_each(|x| x.x = f32::NAN),
            _ => {}
        }
        a
    }
}

struct MutantFixture {
    inner: FakeStageFixture,
    fault: Fault,
}

impl ConformanceFixture for MutantFixture {
    fn stage(&self) -> Box<dyn Stage> {
        Box::new(Mutant {
            inner: self.inner.stage(),
            fault: self.fault,
            last: Vec::new(),
        })
    }
    fn cause(&self, stage: &mut dyn Stage, signal: &Signal) -> Supported {
        self.inner.cause(stage, signal)
    }
}

/// Every fault with a start of the rule that must fail because of it.
const MUTANTS: [(Fault, &str); 12] = [
    (Fault::AcceptUnsupported, "show: a kind without a builder"),
    (Fault::AcceptInvalid, "show: a field that cannot be read"),
    (Fault::PartialShow, "show: after a refusal the old scene"),
    (
        Fault::PutAnywhere,
        "change: a parent that is not on the stage",
    ),
    (
        Fault::RemoveMissingIsFine,
        "change: a replaced identity was there once",
    ),
    (
        Fault::BatchReversed,
        "change: the changes before the failing one",
    ),
    (
        Fault::BatchContinues,
        "change: the changes after the failing one",
    ),
    (Fault::SignalsLost, "signals: a page at a time"),
    (
        Fault::SignalsRepeated,
        "signals: nothing is delivered twice",
    ),
    (
        Fault::SignalsNewestFirst,
        "signals: what happened, oldest first",
    ),
    (Fault::GhostAnchor, "anchors: only nodes that were shown"),
    (Fault::NanAnchor, "anchors: finite places"),
];

#[test]
fn the_wrapper_without_a_fault_passes() {
    let r = run_conformance(&MutantFixture {
        inner: FakeStageFixture::new(),
        fault: Fault::None,
    });
    assert!(r.is_complete(), "{:#?} {:#?}", r.failures(), r.skipped());
}

#[test]
fn every_mutant_is_noticed_by_its_rule() {
    for (fault, rule) in MUTANTS {
        let report = run_conformance(&MutantFixture {
            inner: FakeStageFixture::new(),
            fault,
        });
        assert!(
            report.failures().iter().any(|f| f.starts_with(rule)),
            "{fault:?} not caught by {rule:?}: {:#?}",
            report.failures()
        );
    }
}
