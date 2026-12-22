//! Where an answer came from.
//!
//! Pattern: State - the three ways an answer reaches the caller; never silent about an old one.

use std::time::Duration;

/// Pattern: State - how an answer was served. A closed set read in one place (the program shows it).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Served {
    /// Just fetched from the source.
    Network,
    /// Served from the cache because the source's `Expires` has not passed; `age` is the time since it was fetched.
    Cache {
        /// Time since the answer was fetched.
        age: Duration,
    },
    /// The source cannot be reached; this is the last answer, possibly past its `Expires`; `age` is the time since it was fetched.
    Offline {
        /// Time since the answer was fetched.
        age: Duration,
    },
}

impl Served {
    /// The age of the answer, `None` for one just fetched.
    #[must_use]
    pub fn age(self) -> Option<Duration> {
        match self {
            Self::Network => None,
            Self::Cache { age } | Self::Offline { age } => Some(age),
        }
    }
}
