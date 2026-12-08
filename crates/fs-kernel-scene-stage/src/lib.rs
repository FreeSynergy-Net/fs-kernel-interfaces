//! Pattern: Strategy in a Registry ([`Scene3d`] is ONE renderer of the object tree, key `scene3d`) + Observer ([`Signal`]s leave the
//! engine and become commands); deviation: the observer is polled once per frame, the engine never calls back into a module.
//!
//! The contract `scene-stage`: what a 3D engine is told to show and what it reports back. Logic never lives in the engine:
//!
//! 1. A module is asked for a tree with the form `scene@1.0.0`. By that form's channels it gives, per object, the scene fields it
//!    wants to give ([`vocabulary::field`]) - which model, where, whether it is solid. An object that gives none is still drawable.
//! 2. [`Scene3d`] turns that object tree into a scene tree in the vocabulary of [`vocabulary::kind`] (after glTF 2.0). It is pure:
//!    no reading, no rights, no drawing, and NO knowledge of any object kind - so persons and every other module object are drawable
//!    without a line of code per kind.
//! 3. The engine adapter implements [`Stage`]: it takes the scene tree and later changes, simulates and draws.
//! 4. The engine draws no text: it reports where labelled nodes sit on the picture ([`Anchor`]) and the host draws the labels.
//! 5. The engine reports [`Signal`]s (picked, contact, came to rest). A form description says which signal becomes which command
//!    ([`OnSignal`], data); the host sends it through `Dispatch` like every other command. What a contact MEANS is decided there.
//!
//! How the picture reaches the window is the other contract, `fs-kernel-scene-frame`. Not in here: any engine type, game rules, file
//! formats, the model data itself (module `model`).

mod anchor;
mod on_signal;
pub mod refuse;
mod renderer;
mod signal;
mod stage;
pub mod vocabulary;

#[cfg(feature = "conformance")]
pub mod conformance;

pub use anchor::Anchor;
pub use on_signal::OnSignal;
pub use renderer::Scene3d;
pub use signal::Signal;
pub use stage::{SceneChange, Stage};
