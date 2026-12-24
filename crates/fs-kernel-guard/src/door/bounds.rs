//! The size a guard tree may have.
//!
//! Pattern: Value Object - a bound is data, with documented defaults.

use fs_kernel_types::TypeProblem;

/// The default deepest tree.
pub const DEFAULT_MAX_DEPTH: usize = 8;
/// The default largest number of nodes.
pub const DEFAULT_MAX_NODES: usize = 64;
/// The default longest allow-list (`PositiveRef::Listed`).
pub const DEFAULT_MAX_LISTED: usize = 64;

/// Pattern: Value Object - how deep and how large a guard tree may be. A tree over the bound is refused, never evaluated partly.
/// Defaults: depth [`DEFAULT_MAX_DEPTH`] (a leaf alone is depth 1), [`DEFAULT_MAX_NODES`] nodes (every node counts) and
/// [`DEFAULT_MAX_LISTED`] participants in one allow-list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuardBounds {
    deepest: usize,
    largest: usize,
    longest_list: usize,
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
            deepest: max_depth,
            largest: max_nodes,
            longest_list: DEFAULT_MAX_LISTED,
        })
    }

    /// The same bounds with an allow-list of at most `max_listed` participants (at least 1).
    ///
    /// # Errors
    /// `OutOfRange`: a bound of 0 would refuse every allow-list.
    pub fn with_max_listed(self, max_listed: usize) -> Result<Self, TypeProblem> {
        if max_listed == 0 {
            return Err(TypeProblem::OutOfRange);
        }
        Ok(Self {
            longest_list: max_listed,
            ..self
        })
    }

    /// The longest allow-list.
    #[must_use]
    pub fn max_listed(&self) -> usize {
        self.longest_list
    }

    /// The deepest tree.
    #[must_use]
    pub fn max_depth(&self) -> usize {
        self.deepest
    }

    /// The most nodes.
    #[must_use]
    pub fn max_nodes(&self) -> usize {
        self.largest
    }
}

impl Default for GuardBounds {
    fn default() -> Self {
        Self {
            deepest: DEFAULT_MAX_DEPTH,
            largest: DEFAULT_MAX_NODES,
            longest_list: DEFAULT_MAX_LISTED,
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
        assert_eq!(d.max_listed(), 64);
        assert!(d.with_max_listed(0).is_err());
        assert!(GuardBounds::new(0, 5).is_err());
        assert!(GuardBounds::new(5, 0).is_err());
        assert_eq!(GuardBounds::new(2, 3).expect("bounds").max_nodes(), 3);
    }
}
