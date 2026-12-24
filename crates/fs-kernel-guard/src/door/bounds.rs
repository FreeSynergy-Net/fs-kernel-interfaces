//! The size a guard tree may have.
//!
//! Pattern: Value Object - a bound is data, with documented defaults.

use fs_kernel_types::TypeProblem;

/// The default deepest tree.
pub const DEFAULT_MAX_DEPTH: usize = 8;
/// The default largest number of nodes.
pub const DEFAULT_MAX_NODES: usize = 64;

/// Pattern: Value Object - how deep and how large a guard tree may be. A tree over the bound is refused, never evaluated partly.
/// Defaults: depth [`DEFAULT_MAX_DEPTH`] (a leaf alone is depth 1) and [`DEFAULT_MAX_NODES`] nodes (every node counts).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuardBounds {
    max_depth: usize,
    max_nodes: usize,
}

impl GuardBounds {
    /// Bounds of `max_depth` and `max_nodes`, both at least 1.
    ///
    /// # Errors
    /// `OutOfRange`: a bound of 0 would refuse every guard.
    pub fn new(max_depth: usize, max_nodes: usize) -> Result<Self, TypeProblem> {
        if max_depth == 0 || max_nodes == 0 {
            return Err(TypeProblem::OutOfRange);
        }
        Ok(Self {
            max_depth,
            max_nodes,
        })
    }

    /// The deepest tree.
    #[must_use]
    pub fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// The most nodes.
    #[must_use]
    pub fn max_nodes(&self) -> usize {
        self.max_nodes
    }
}

impl Default for GuardBounds {
    fn default() -> Self {
        Self {
            max_depth: DEFAULT_MAX_DEPTH,
            max_nodes: DEFAULT_MAX_NODES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_documented_and_zero_is_refused() {
        let d = GuardBounds::default();
        assert_eq!((d.max_depth(), d.max_nodes()), (8, 64));
        assert!(GuardBounds::new(0, 5).is_err());
        assert!(GuardBounds::new(5, 0).is_err());
        assert_eq!(GuardBounds::new(2, 3).expect("bounds").max_nodes(), 3);
    }
}
