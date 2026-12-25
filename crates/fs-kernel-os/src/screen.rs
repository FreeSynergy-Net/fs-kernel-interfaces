//! What the machine shows: the screens and the windows that exist, and nothing more.
//!
//! Pattern: Strategy - one source per OS (the X11 or Wayland desktop, the Windows desktop). This part only LISTS. It carries no
//! pixels and no permission: a picture of a screen or a window is a later, separate part that needs the person's own consent
//! (the whole-screen question is asked every time, never remembered). A source that cannot list says so with an [`OsRefusal`];
//! an empty list is an answer ("nothing is shown"), never a stand-in for "cannot ask".

use crate::OsRefusal;

/// Pattern: Value Object - the id of one screen, valid for one source and one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScreenId(u64);

impl ScreenId {
    /// The id the source gave.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// The number, for a source to find the screen again.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Pattern: Value Object - the id of one window, valid for one source and one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowId(u64);

impl WindowId {
    /// The id the source gave.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// The number, for a source to find the window again.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Pattern: Value Object - one screen (monitor) as the system reports it.
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenInfo {
    /// The id for asking this screen again.
    pub id: ScreenId,
    /// The name the system gives (may be empty).
    pub name: String,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// The scale factor (1.0 = none).
    pub scale: f32,
    /// Whether this is the primary screen.
    pub primary: bool,
}

/// Pattern: Value Object - one window as the system reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowInfo {
    /// The id for asking this window again.
    pub id: WindowId,
    /// The title (may be empty).
    pub title: String,
    /// The name of the program that owns it (may be empty).
    pub app_name: String,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Whether the window is minimized (it has no picture then).
    pub minimized: bool,
}

/// Pattern: Strategy - the list of what the machine shows. Listing only; no pixels, no input.
pub trait ScreenSource: Send + Sync {
    /// The screens now.
    ///
    /// # Errors
    ///
    /// When the source cannot be asked (no display, no permission): never an empty list in its place.
    fn screens(&self) -> Result<Vec<ScreenInfo>, OsRefusal>;

    /// The windows now.
    ///
    /// # Errors
    ///
    /// When the source cannot be asked (a desktop that does not tell, such as a native Wayland session): never an empty list in
    /// its place.
    fn windows(&self) -> Result<Vec<WindowInfo>, OsRefusal>;
}
