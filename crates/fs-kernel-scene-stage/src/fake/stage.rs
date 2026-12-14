//! `Stage` of the fake.
//!
//! Pattern: Fake behind the Bridge trait; the scene is kept as the tree that was shown, changes edit that tree.

use super::check::check;
use crate::vocabulary::field;
use crate::{Anchor, SceneChange, Signal, Stage, refuse};
use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::Node;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

/// How many signals one call of `signals` hands out at most.
pub const PAGE: usize = 64;

/// An engine that keeps the tree it was shown.
#[derive(Default)]
pub struct FakeStage {
    pub(super) scene: Option<Node>,
    pub(super) waiting: Arc<Mutex<VecDeque<Signal>>>,
}

impl FakeStage {
    /// An empty stage that hands out the signals the fixture queues in `waiting`.
    #[must_use]
    pub(super) fn with_queue(waiting: Arc<Mutex<VecDeque<Signal>>>) -> Self {
        Self {
            scene: None,
            waiting,
        }
    }
}

/// The node of this identity, wherever it hangs.
fn find<'a>(node: &'a mut Node, id: &str) -> Option<&'a mut Node> {
    if node.id == id {
        return Some(node);
    }
    node.children.iter_mut().find_map(|c| find(c, id))
}

/// Take the node of this identity out of the tree; `true` if it was there.
fn take(node: &mut Node, id: &str) -> bool {
    if let Some(i) = node.children.iter().position(|c| c.id == id) {
        node.children.remove(i);
        return true;
    }
    node.children.iter_mut().any(|c| take(c, id))
}

fn labelled(node: &Node, out: &mut Vec<String>) {
    if !node.id.is_empty() && node.values.iter().any(|v| v.path == field::LABEL) {
        out.push(node.id.clone());
    }
    node.children.iter().for_each(|c| labelled(c, out));
}

impl Stage for FakeStage {
    fn show(&mut self, scene: &Node) -> Result<(), Refusal> {
        check(scene)?;
        self.scene = Some(scene.clone());
        Ok(())
    }

    fn change(&mut self, changes: &[SceneChange]) -> Result<(), Refusal> {
        for change in changes {
            let root = self
                .scene
                .as_mut()
                .ok_or_else(|| refuse::not_found("nothing is shown"))?;
            match change {
                SceneChange::Put { parent, node } => {
                    check(node)?;
                    if !node.id.is_empty() && take_replace(root, node) {
                        continue;
                    }
                    let to = if parent.is_empty() {
                        Some(&mut *root)
                    } else {
                        find(root, parent)
                    };
                    to.ok_or_else(|| refuse::not_found(parent))?
                        .children
                        .push(node.clone());
                }
                SceneChange::Remove { id } => {
                    if !take(root, id) {
                        return Err(refuse::not_found(id));
                    }
                }
            }
        }
        Ok(())
    }

    fn signals(&mut self) -> Vec<Signal> {
        let mut q = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        let n = q.len().min(PAGE);
        q.drain(..n).collect()
    }

    fn anchors(&mut self) -> Vec<Anchor> {
        let mut ids = Vec::new();
        if let Some(root) = &self.scene {
            labelled(root, &mut ids);
        }
        ids.into_iter()
            .zip(1_u16..)
            .map(|(node, n)| Anchor {
                node,
                x: f32::from(n) * 10.0,
                y: f32::from(n) * 5.0,
                distance: f32::from(n),
                in_sight: true,
            })
            .collect()
    }
}

/// Replace the node of the same identity in place (it keeps its position among its siblings); `true` if there was one.
fn take_replace(root: &mut Node, node: &Node) -> bool {
    match find(root, &node.id) {
        Some(old) => {
            *old = node.clone();
            true
        }
        None => false,
    }
}
