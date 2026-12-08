//! The stage kit run over a fake engine, and every row is proven to fail on a deliberately wrong one.
//! Pattern: Fake (test double) with switchable faults (the mutants).
#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_conformance::{Applied, Mutant, MutantId, Options, RuleId, prove, run};
use fs_interfaces::module::Refusal;
use fs_interfaces::object::Node;
use fs_kernel_scene_stage::conformance::{Provoked, StageFixture, StageSuite, rows};
use fs_kernel_scene_stage::vocabulary::{field, kind, signal};
use fs_kernel_scene_stage::{Anchor, SceneChange, Signal, Stage, refuse};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    None,
    RefusesPlain,
    TakesUnknownKind,
    TakesAnyPlace,
    HalfShows,
    Merges,
    RemovesNothingQuietly,
    PutDoubles,
    LeavesChildren,
    GoesOn,
    KeepsSignals,
    AnchorsEverything,
}

fn value<'a>(node: &'a Node, path: &str) -> Option<&'a str> {
    node.values
        .iter()
        .find(|v| v.path == path)
        .map(|v| v.text.as_str())
}

struct Fake {
    fault: Fault,
    /// Every node with the identity of its parent ("" for the root).
    nodes: Vec<(String, Node)>,
    signals: Vec<Signal>,
}

impl Fake {
    fn new() -> Self {
        Self {
            fault: Fault::None,
            nodes: Vec::new(),
            signals: Vec::new(),
        }
    }

    fn check(&self, node: &Node) -> Result<(), Refusal> {
        let known = [kind::GROUP, kind::MARKER].contains(&node.kind.as_str());
        if !known && self.fault != Fault::TakesUnknownKind {
            return Err(refuse::unsupported(&node.kind));
        }
        let place = value(node, field::PLACE);
        if place.is_some_and(|p| p.split_whitespace().count() != 10)
            && self.fault != Fault::TakesAnyPlace
        {
            return Err(refuse::invalid(field::PLACE));
        }
        node.children.iter().try_for_each(|c| self.check(c))
    }

    fn insert(&mut self, parent: &str, node: &Node) {
        self.nodes.push((parent.into(), node.clone()));
        for child in &node.children {
            self.insert(&node.id, child);
        }
    }

    fn take(&mut self, id: &str) {
        self.nodes.retain(|(_, n)| n.id != id);
        if self.fault == Fault::LeavesChildren {
            return;
        }
        let below: Vec<String> = self
            .nodes
            .iter()
            .filter(|(parent, _)| parent == id)
            .map(|(_, n)| n.id.clone())
            .collect();
        for child in below {
            self.take(&child);
        }
    }

    fn has(&self, id: &str) -> bool {
        self.nodes.iter().any(|(_, n)| n.id == id)
    }

    fn apply(&mut self, change: &SceneChange) -> Result<(), Refusal> {
        match change {
            SceneChange::Put { parent, node } => {
                self.check(node)?;
                if !parent.is_empty() && !self.has(parent) {
                    return Err(refuse::not_found(parent));
                }
                if self.fault != Fault::PutDoubles {
                    self.take(&node.id);
                }
                self.insert(parent, node);
            }
            SceneChange::Remove { id } => {
                if !self.has(id) && self.fault != Fault::RemovesNothingQuietly {
                    return Err(refuse::not_found(id));
                }
                if self.fault == Fault::PutDoubles {
                    let at = self.nodes.iter().position(|(_, n)| n.id == *id);
                    if let Some(at) = at {
                        self.nodes.remove(at);
                    }
                } else {
                    self.take(id);
                }
            }
        }
        Ok(())
    }
}

impl Stage for Fake {
    fn show(&mut self, scene: &Node) -> Result<(), Refusal> {
        if self.fault == Fault::RefusesPlain {
            return Err(refuse::unsupported("everything"));
        }
        if self.fault == Fault::HalfShows {
            self.nodes.clear();
            self.insert("", scene);
        }
        self.check(scene)?;
        if self.fault != Fault::Merges {
            self.nodes.clear();
        }
        self.insert("", scene);
        Ok(())
    }

    fn change(&mut self, changes: &[SceneChange]) -> Result<(), Refusal> {
        let mut first = Ok(());
        for change in changes {
            let answer = self.apply(change);
            if self.fault != Fault::GoesOn {
                answer?;
            } else if first.is_ok() {
                first = answer;
            }
        }
        first
    }

    fn signals(&mut self) -> Vec<Signal> {
        if self.fault == Fault::KeepsSignals {
            self.signals.clone()
        } else {
            std::mem::take(&mut self.signals)
        }
    }

    fn anchors(&mut self) -> Vec<Anchor> {
        self.nodes
            .iter()
            .filter(|(_, n)| {
                value(n, field::LABEL).is_some() || self.fault == Fault::AnchorsEverything
            })
            .map(|(_, n)| Anchor {
                node: n.id.clone(),
                x: 0.0,
                y: 0.0,
                distance: 1.0,
                in_sight: true,
            })
            .collect()
    }
}

impl StageFixture for Fake {
    fn stage(&mut self) -> &mut dyn Stage {
        self
    }

    fn pick(&mut self, node: &Node) -> Provoked {
        self.signals.push(Signal {
            key: signal::PICKED.into(),
            node: node.id.clone(),
            of: value(node, field::OF).unwrap_or_default().into(),
            ..Signal::default()
        });
        Provoked::Done
    }

    fn draw(&mut self) -> Provoked {
        Provoked::Done
    }
}

/// One wrong behaviour and the row that must catch it.
struct Wrong(&'static str, Fault, RuleId);

impl Mutant<Fake> for Wrong {
    fn id(&self) -> MutantId {
        MutantId::new(self.0)
    }
    fn must_fail(&self) -> Vec<RuleId> {
        vec![self.2]
    }
    fn apply(&self, fixture: &mut Fake) -> Applied {
        fixture.fault = self.1;
        Applied::Yes
    }
}

fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the double never waits"),
    }
}

#[test]
fn the_fake_stage_conforms_and_every_row_can_fail() {
    let report = now(run(&StageSuite, &mut Fake::new(), &Options::default()));
    assert!(
        report.is_conformant() && report.skipped.is_empty(),
        "{report:?}"
    );
    let wrong = [
        Wrong("refuses-plain", Fault::RefusesPlain, rows::PLAIN),
        Wrong("takes-unknown", Fault::TakesUnknownKind, rows::UNKNOWN_KIND),
        Wrong("takes-any-place", Fault::TakesAnyPlace, rows::UNREADABLE),
        Wrong("half-shows", Fault::HalfShows, rows::ALL_OR_NOTHING),
        Wrong("merges", Fault::Merges, rows::REPLACES),
        Wrong(
            "removes-quietly",
            Fault::RemovesNothingQuietly,
            rows::ADDRESSES,
        ),
        Wrong("put-doubles", Fault::PutDoubles, rows::PUTS),
        Wrong("leaves-children", Fault::LeavesChildren, rows::SUBTREE),
        Wrong("goes-on", Fault::GoesOn, rows::IN_ORDER),
        Wrong("keeps-signals", Fault::KeepsSignals, rows::SIGNALS),
        Wrong("anchors-all", Fault::AnchorsEverything, rows::ANCHORS),
    ];
    let mutants: Vec<Box<dyn Mutant<Fake>>> = wrong
        .into_iter()
        .map(|w| Box::new(w) as Box<dyn Mutant<Fake>>)
        .collect();
    let fresh = || Box::new(Fake::new());
    let proof = now(prove(&StageSuite, &fresh, &mutants, &Options::default()));
    assert!(proof.is_proven(), "{proof:?}");
}
