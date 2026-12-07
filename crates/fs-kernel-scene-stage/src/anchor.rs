//! Pattern: Value Object - a place on the picture.
//!
//! Where on the picture a node sits, so the host can draw text there.

/// The place of one labelled node on the picture of the same step.
///
/// The engine draws no text: names, numbers and every other label are drawn by the host's GUI over the picture, with the host's
/// fonts, scripts and settings. (Lettering that is part of a thing - a sign, a book cover - is a texture of its model, not a label.)
#[derive(Clone, Debug, PartialEq)]
pub struct Anchor {
    /// The identity of the object.
    pub node: String,
    /// Position on the picture in physical pixels, origin top left; the point above the node where a label belongs.
    pub x: f32,
    pub y: f32,
    /// Distance from the camera in metres (the host may shrink or fade far labels and sorts overlapping ones by it).
    pub distance: f32,
    /// `false`: the point is hidden behind something solid; the host decides whether to show the label faded or not at all.
    pub in_sight: bool,
}
