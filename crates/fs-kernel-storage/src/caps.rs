//! `StorageCaps`: what a provider can do, built flag by flag.
//!
//! Pattern: Value object with builders (`non_exhaustive`: a later flag is additive).

/// What a provider can do (ADR 0070 `StorageCaps`); the window shows the rest locked. `non_exhaustive`: build it with
/// [`StorageCaps::none`] and the `with_*` builders, so a later flag is additive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[allow(clippy::struct_excessive_bools)]
pub struct StorageCaps {
    /// `create`.
    pub create: bool,
    /// `write`.
    pub write: bool,
    /// `rename`.
    pub rename: bool,
    /// `move_to`.
    pub move_to: bool,
    /// `copy_to`.
    pub copy: bool,
    /// `delete` with `Trash`.
    pub trash: bool,
    /// `restore`.
    pub restore: bool,
    /// Range reads (always true for a conforming provider).
    pub range: bool,
    /// `watch` (push).
    pub watch: bool,
    /// `changes(since)` (delta).
    pub delta_since: bool,
    /// `scope` (everything of one generator).
    pub scope: bool,
    /// `replace` (the content of a file by its id, against an expected revision).
    pub replace: bool,
}

impl StorageCaps {
    /// Nothing offered (every flag off).
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// Set `create` (`create`).
    #[must_use]
    pub fn with_create(mut self, on: bool) -> Self {
        self.create = on;
        self
    }

    /// Set `write` (`write`).
    #[must_use]
    pub fn with_write(mut self, on: bool) -> Self {
        self.write = on;
        self
    }

    /// Set `rename` (`rename`).
    #[must_use]
    pub fn with_rename(mut self, on: bool) -> Self {
        self.rename = on;
        self
    }

    /// Set `move_to` (`move_to`).
    #[must_use]
    pub fn with_move_to(mut self, on: bool) -> Self {
        self.move_to = on;
        self
    }

    /// Set `copy` (`copy_to`).
    #[must_use]
    pub fn with_copy(mut self, on: bool) -> Self {
        self.copy = on;
        self
    }

    /// Set `trash` (`delete` with `Trash`).
    #[must_use]
    pub fn with_trash(mut self, on: bool) -> Self {
        self.trash = on;
        self
    }

    /// Set `restore` (`restore`).
    #[must_use]
    pub fn with_restore(mut self, on: bool) -> Self {
        self.restore = on;
        self
    }

    /// Set `range` (Range reads (always true for a conforming provider)).
    #[must_use]
    pub fn with_range(mut self, on: bool) -> Self {
        self.range = on;
        self
    }

    /// Set `watch` (`watch` (push)).
    #[must_use]
    pub fn with_watch(mut self, on: bool) -> Self {
        self.watch = on;
        self
    }

    /// Set `delta_since` (`changes(since)` (delta)).
    #[must_use]
    pub fn with_delta_since(mut self, on: bool) -> Self {
        self.delta_since = on;
        self
    }

    /// Set `scope` (`scope` (everything of one generator)).
    #[must_use]
    pub fn with_scope(mut self, on: bool) -> Self {
        self.scope = on;
        self
    }

    /// Set `replace` (`replace` (the content of a file by its id, against an expected revision)).
    #[must_use]
    pub fn with_replace(mut self, on: bool) -> Self {
        self.replace = on;
        self
    }
}
