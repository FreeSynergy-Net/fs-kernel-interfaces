//! The engine side: what is on the stage.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::Node;

use crate::{Anchor, Signal};

/// One change of the scene after it was shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SceneChange {
    /// Insert the node (with its children) under `parent`, or replace the node of the same identity. An empty `parent` = the root.
    Put { parent: String, node: Node },
    /// Take the node of this identity and everything below it away.
    Remove { id: String },
}

/// Pattern: Bridge (implementation side) - the scene inside an engine. Implemented by the engine adapter (the wrapper around Bevy)
/// and by the proxy to an engine in another process; lives beside `fs_scene_frame::FrameSource` on the same object.
///
/// Who owns a place: the module, for everything it placed. The exception is a node whose body is `moving`: after it was put, the
/// ENGINE moves it, and a later `Put` that carries no `scene.place` leaves it where the simulation has it. A `Put` WITH a place
/// is the module saying "it is here now" (a reset, a teleport). The engine never writes a place back by itself; it reports
/// `scene.rest`, and a rule of the form decides whether that becomes a command.
pub trait Stage {
    /// Show this scene tree (the output of the renderer `scene3d`), replacing what was there.
    ///
    /// # Errors
    /// `unsupported`: a node kind or field this engine has no builder for (the detail names it). Nothing was changed.
    #[allow(clippy::result_large_err)]
    fn show(&mut self, scene: &Node) -> Result<(), Refusal>;

    /// Apply changes in order, before the next picture.
    ///
    /// # Errors
    /// `unsupported` as in [`Stage::show`]; `not-found`: a parent or node that is not on the stage. Changes before the failing one
    /// stay applied.
    #[allow(clippy::result_large_err)]
    fn change(&mut self, changes: &[SceneChange]) -> Result<(), Refusal>;

    /// What happened since the last call, oldest first. The caller asks once per picture.
    fn signals(&mut self) -> Vec<Signal>;

    /// Where the labelled nodes (`scene.label`) sit on the picture drawn last; nodes outside the picture are left out. The caller
    /// asks once per picture and draws the labels itself.
    fn anchors(&mut self) -> Vec<Anchor>;
}
