//! Pattern: Published Language - the fixed names both sides of the contract use.
//!
//! The words of a scene, fixed once. Coordinates, units and names follow glTF 2.0 (Khronos; right-handed, +Y up, metres, radians,
//! rotation as a unit quaternion x y z w); lights follow `KHR_lights_punctual`. Numbers are decimal text separated by one space.
//!
//! These are names, not an enum: the engine adapter holds one builder object per [`kind`] in a registry, and a plugin (physics,
//! avatars) adds its own kinds and fields the same way. A kind the engine has no builder for is refused visibly (`unsupported`).

/// The form whose channels name the scene fields a module is asked for.
pub const FORM: &str = "scene@1.0.0";

/// The key of the renderer in the renderer registry.
pub const RENDERER: &str = "scene3d";

/// Kinds of nodes in a scene tree (the output of the renderer, the input of the engine).
pub mod kind {
    /// Only groups its children (and may place them).
    pub const GROUP: &str = "scene.group";
    /// An instance of a 3D model (field [`super::field::MODEL`]).
    pub const MODEL: &str = "scene.model";
    /// The stand-in for an object that gives no model: a neutral marker with its label. The engine lays markers without a place
    /// out by itself. This is what makes every object drawable from the first day.
    pub const MARKER: &str = "scene.marker";
    /// A thing the engine builds itself from a small recipe (fields [`super::field::GENERATOR`], [`super::field::RECIPE`]): a
    /// generated figure, plant ... The generators are objects in a registry of the engine adapter, one per key.
    pub const GENERATED: &str = "scene.generated";
    /// A plain body without a model: a ground, a board, a wall, a ball (fields [`super::field::FORM`], [`super::field::SIZE`],
    /// [`super::field::COLOR`]). The forms are objects in a registry of the engine adapter.
    pub const SHAPE: &str = "scene.shape";
    /// A camera (glTF `camera`).
    pub const CAMERA: &str = "scene.camera";
    /// A light (`KHR_lights_punctual`).
    pub const LIGHT: &str = "scene.light";
}

/// Fields of a node. A module gives them through the channels of [`FORM`]; the renderer passes them on unchanged.
/// Channel and field follow one rule: field = [`field::PREFIX`] + channel with every `-` read as `.` (`camera-yfov` =
/// `scene.camera.yfov`); so a field segment never contains `-`. The one exception is the channel `name`, the plain field `name`.
pub mod field {
    /// Prefix of every scene field; the renderer keeps exactly the values that start with it.
    pub const PREFIX: &str = "scene.";
    /// Says that the object IS a scene thing of this kind (one of [`super::kind`]), e.g. a camera. Absent for ordinary objects.
    pub const KIND: &str = "scene.kind";
    /// Set by the renderer, never by a module: the kind of the OBJECT the node stands for (`Person`, `ChessPiece`), so a signal
    /// can name it again.
    pub const OF: &str = "scene.of";
    /// The identity of the `model` object to show.
    pub const MODEL: &str = "scene.model";
    /// For [`super::kind::GENERATED`]: the key of the generator (`symbios` ...).
    pub const GENERATOR: &str = "scene.generator";
    /// For [`super::kind::GENERATED`]: the recipe as the text the generator reads. Small (kilobytes); the mesh never travels.
    pub const RECIPE: &str = "scene.recipe";
    /// For [`super::kind::SHAPE`]: `plane`, `box`, `sphere` or `cylinder` (a plugin adds more).
    pub const FORM: &str = "scene.shape.form";
    /// For [`super::kind::SHAPE`]: its extent in metres, `x y z` (a plane ignores `y`).
    pub const SIZE: &str = "scene.shape.size";
    /// A plain color, linear RGB `r g b` in 0..1 (shapes and markers).
    pub const COLOR: &str = "scene.color";
    /// Where, relative to the parent: `tx ty tz  qx qy qz qw  sx sy sz` (ten numbers). Absent = the parent's place.
    pub const PLACE: &str = "scene.place";
    /// A short text shown at the node (a name over a figure). For an ordinary object (one that does not say `scene.kind`) the
    /// renderer sets it from `name` if the module gives none; cameras, lights and groups get a label only if the module gives one. Drawn by
    /// the HOST at the node's anchor, never by the engine.
    pub const LABEL: &str = "scene.label";
    /// Its part in the simulation: `fixed` (others collide with it), `moving` (the engine moves it), `sensor` (reports contact,
    /// blocks nothing). Absent = no part.
    pub const BODY: &str = "scene.body";
    /// The name of the animation clip of the model to play; a finished clip is reported.
    pub const CLIP: &str = "scene.clip";
    /// On the root: the color behind everything, linear RGB `r g b` in 0..1. Absent = the engine's neutral dark default.
    pub const BACKGROUND: &str = "scene.background";
    /// On the root: light from everywhere, as illuminance in lux (like a directional light). The engine adapter converts to its own
    /// unit and says how. Absent = a default that makes unlit scenes readable.
    pub const AMBIENT: &str = "scene.ambient";
    /// Camera: who moves it from raw input - `none` (only the module places it) or `orbit` (drag turns around the parent, wheel
    /// zooms). One object per value in the engine adapter; a plugin adds more (`first-person` ...). Absent = `none`.
    pub const CAMERA_CONTROL: &str = "scene.camera.control";
    /// Camera: vertical field of view in radians (glTF `yfov`).
    pub const CAMERA_YFOV: &str = "scene.camera.yfov";
    /// Light: `directional`, `point` or `spot`.
    pub const LIGHT_TYPE: &str = "scene.light.type";
    /// Light: intensity (lux for directional, candela otherwise).
    pub const LIGHT_INTENSITY: &str = "scene.light.intensity";
    /// Light: linear RGB, `r g b` in 0..1.
    pub const LIGHT_COLOR: &str = "scene.light.color";
    /// In a signal: the point of a pick in world coordinates, `x y z`.
    pub const POINT: &str = "scene.point";
    /// In a command made from a signal: the identity of the second node (contact).
    pub const OTHER: &str = "scene.other";
}

/// Values of [`field::BODY`].
pub mod body {
    pub const FIXED: &str = "fixed";
    pub const MOVING: &str = "moving";
    pub const SENSOR: &str = "sensor";
}

/// Keys of signals the engine reports.
pub mod signal {
    /// A node that stands for an object (it has an identity) was pressed (value [`super::field::POINT`]). Every such node can be
    /// picked; whether a pick means anything is decided by the form's `OnSignal` lines, not by a field.
    pub const PICKED: &str = "scene.picked";
    /// Two bodies began to touch (`other` is set).
    pub const CONTACT_BEGAN: &str = "scene.contact.began";
    /// Two bodies stopped touching (`other` is set).
    pub const CONTACT_ENDED: &str = "scene.contact.ended";
    /// A moving body came to rest (value [`super::field::PLACE`]): the moment a module may store where it ended.
    pub const REST: &str = "scene.rest";
    /// A clip finished (value [`super::field::CLIP`]).
    pub const CLIP_FINISHED: &str = "scene.clip.finished";
}
