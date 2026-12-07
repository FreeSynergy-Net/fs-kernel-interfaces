//! Pattern: Value Object - raw input and time as plain data.
//!
//! What the host sends to the engine with every step: time and raw input.
//!
//! The host owns window and input. Meaningful actions ("move pawn e2 to e4", "open the menu") are commands to modules and never
//! pass through here; this is only the raw input a simulation needs at once (camera, steering, picking).

use std::time::Duration;

/// Raw input in the coordinates of the picture (physical pixels, origin top left). A small closed set read in one place (the
/// engine adapter); names and meaning follow W3C Pointer Events and UI Events (`KeyboardEvent.code`).
#[derive(Clone, Debug, PartialEq)]
pub enum SceneInput {
    PointerMoved {
        x: f32,
        y: f32,
    },
    /// `button` as in W3C `MouseEvent.button` (0 = main, 1 = middle, 2 = secondary).
    PointerButton {
        button: u8,
        down: bool,
    },
    PointerLeft,
    Wheel {
        dx: f32,
        dy: f32,
    },
    /// `code` is the W3C `KeyboardEvent.code` (physical key, e.g. `KeyW`, `Space`).
    Key {
        code: String,
        down: bool,
    },
    /// The picture has or lost the keyboard focus inside the host's GUI.
    Focus(bool),
}

/// One step: how much time passed and what the user did meanwhile.
#[derive(Clone, Debug, PartialEq)]
pub struct Tick {
    pub delta: Duration,
    pub input: Vec<SceneInput>,
}
