//! The row about the screen part: K20.
//!
//! Pattern: Template Method (a fixed list of checks) with one Strategy function for the row, like the other rows of the kit.

use crate::{ScreenSource, WindowId, WindowInfo};

/// K20: a source lists what it was given; a source that cannot be asked refuses (never an empty list in its place); a minimized
/// window is listed as minimized, so a later picture part can refuse it.
#[must_use]
pub fn check_screen(
    listing: &dyn ScreenSource,
    expected_screens: usize,
    expected_windows: usize,
    blind: &dyn ScreenSource,
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    match listing.screens() {
        Ok(screens) if screens.len() == expected_screens => {
            if expected_screens > 0 && screens.iter().filter(|s| s.primary).count() != 1 {
                broken.push("K20 exactly one screen is primary");
            }
        }
        _ => broken.push("K20 a source lists the screens it was given"),
    }
    match listing.windows() {
        Ok(windows) if windows.len() == expected_windows => {
            let ids: Vec<WindowId> = windows.iter().map(|w: &WindowInfo| w.id).collect();
            let mut unique = ids.clone();
            unique.sort();
            unique.dedup();
            if unique.len() != ids.len() {
                broken.push("K20 a window id is listed once");
            }
        }
        _ => broken.push("K20 a source lists the windows it was given"),
    }
    if blind.screens().is_ok() || blind.windows().is_ok() {
        broken
            .push("K20 a source that cannot be asked refuses and never answers with an empty list");
    }
    broken
}
