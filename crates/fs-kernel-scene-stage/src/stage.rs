//! Pattern: Bridge (implementation side) - the scene inside an engine.
//!
//! The engine side: what is on the stage.

use fs_kernel_interfaces::module::Refusal;
use fs_kernel_interfaces::object::Node;

use crate::{Anchor, Signal};

/// One change of the scene after it was shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SceneChange {
    /// Insert the node (with its children) as the last child of `parent`, or replace the node of the same identity (it keeps its
    /// position among its siblings). An empty `parent` = the root node of the shown tree. The node is its full new state: a field
    /// the old node had and the new one lacks is back at its default - with the one exception named at [`Stage`] (`scene.place`
    /// of a moving body). A node without identity cannot be addressed; change it by putting its parent.
    Put { parent: String, node: Node },
    /// Take the node of this identity and everything below it away.
    Remove { id: String },
}

/// Pattern: Bridge (implementation side) - the scene inside an engine. Implemented by the engine adapter (the wrapper around Bevy)
/// and by the proxy to an engine in another process; lives beside `fs_kernel_scene_frame::FrameSource` on the same object.
///
/// Who owns a place: the module, for everything it placed. The exception is a node whose body is `moving`: after it was put, the
/// ENGINE moves it, and a later `Put` that carries no `scene.place` leaves it where the simulation has it. A `Put` WITH a place
/// is the module saying "it is here now" (a reset, a teleport). The engine never writes a place back by itself; it reports
/// `scene.rest`, and a rule of the form decides whether that becomes a command.
pub trait Stage {
    /// Show this scene tree (the output of the renderer `scene3d`), replacing what was there. Allowed before and after the picture
    /// stream is opened. All or nothing: the whole tree is checked first.
    ///
    /// # Errors
    /// [`crate::refuse::unsupported`]: a node kind or field this engine has no builder for; [`crate::refuse::invalid`]: a field
    /// that cannot be read. Nothing was changed. A proxy to an engine in another process also answers
    /// [`crate::refuse::too_large`] (over a limit of the wire, nothing was sent) and [`crate::refuse::unavailable`] (the line or
    /// the engine is gone).
    #[allow(clippy::result_large_err)]
    fn show(&mut self, scene: &Node) -> Result<(), Refusal>;

    /// Apply changes in order, before the next picture.
    ///
    /// # Errors
    /// As [`Stage::show`], and [`crate::refuse::not_found`]: a parent or node that is not on the stage. Each change is all or
    /// nothing by itself; changes before the failing one stay applied, those after it are not tried.
    #[allow(clippy::result_large_err)]
    fn change(&mut self, changes: &[SceneChange]) -> Result<(), Refusal>;

    /// What happened, oldest first, at most a page per call; the rest comes at the next call; none is lost or delivered twice.
    /// The caller asks once per picture.
    fn signals(&mut self) -> Vec<Signal>;

    /// Where the labelled nodes (`scene.label`) sit on the picture drawn last; nodes outside the picture are left out. The caller
    /// asks once per picture and draws the labels itself (it keeps the label texts from the tree it sent; an anchor carries only
    /// the identity).
    fn anchors(&mut self) -> Vec<Anchor>;
}
