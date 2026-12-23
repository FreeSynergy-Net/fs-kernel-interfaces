//! The seat of a module: proof that a connection belongs to one named module.
//!
//! Pattern: Guard (proof object) - a value only the layer that proved the peer makes; whoever holds one may say "this
//! connection is that module". Deviation: Rust cannot hide a constructor from one crate, so the maker says what its caller
//! claims (like `Command::stamped_by_connection`) and the gate `doors` is to list who may call it (card for fs-tool-release).
//! The name is the existing [`ProviderName`] (the one the door stamps as `held_by` in link mode): a module seat is the
//! Context-borne form of it.

use crate::object::{ProfileRef, SEAT_PROFILE_PREFIX};

use super::ProviderName;

/// Pattern: Guard (proof object) - this connection is the seat of ONE module. It grants nothing by itself: what the seat may
/// call is the permit profile `seat.<provider>` ([`ModuleSeat::profile`]), which the module that is called ships as data. A seat
/// whose name maps to no profile name cannot exist, so nobody asks "has it a profile".
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ModuleSeat {
    name: ProviderName,
    profile: ProfileRef,
}

impl ModuleSeat {
    /// The seat of the module `name`, as the door proved it (a key it holds, a link it made, a peer it measured). Only the layer
    /// that owns the connection calls this, with a name it KNOWS; never with one the peer says about itself.
    ///
    /// `None`: the name maps to no profile name (upper case, too long), so no permit profile could ever name it; no seat is made
    /// and the connection stays without one (fail closed).
    #[must_use]
    pub fn verified_by_door(name: ProviderName) -> Option<Self> {
        let profile = ProfileRef::named(&format!("{SEAT_PROFILE_PREFIX}{name}")).ok()?;
        Some(Self { name, profile })
    }

    /// The module this seat is.
    #[must_use]
    pub fn name(&self) -> &ProviderName {
        &self.name
    }

    /// The permit profile of this seat, `seat.<provider>`.
    #[must_use]
    pub fn profile(&self) -> &ProfileRef {
        &self.profile
    }
}
