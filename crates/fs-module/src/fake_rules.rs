//! `FakeRules`: the rights of the fake, apart from its effect, and what the fake offers per kind of command.
//!
//! Pattern: Strategy (test variant of `RightsRules`) - the rule itself is `FakeSource::locked`, the same the level 1 server asks.

use fs_kernel_interfaces::decision::{Decide, Ruling};
use fs_kernel_interfaces::module::{
    Allowed, Ask, Context, Denied, HiddenReason, REVERT_COMMAND, RightsRules, Verdict,
    WATCH_COMMAND,
};

use crate::declared::CommandKind;
use crate::fake::FakeSource;

/// The commands the module OFFERS of one kind (declared, in order): the module lists them in `may`; it checks no rights, the wrapper strikes
/// what the rules deny (see `FakeRules`). Pattern: Fake Object (the same declaration `FakeSource::commands` gives the suite).
pub(crate) fn offered(kind: CommandKind) -> Vec<String> {
    FakeSource::commands()
        .into_iter()
        .filter(|c| c.kind == kind)
        .map(|c| c.key.to_string())
        .collect()
}

/// Pattern: Strategy (test variant of `RightsRules`) - the rights of the fake: the locked card `c3` and the set command `card.clear` are
/// denied (`locked`), everything else is allowed, nothing is hidden. The rule itself is `FakeSource::locked`, the same the level 1 server asks.
#[derive(Clone, Copy, Debug, Default)]
pub struct FakeRules;

/// Why the locked card and the locked set command are refused.
const LOCKED: Denied = Denied::fixed("locked");

impl Decide<Ask<'_>> for FakeRules {
    type Yes = Allowed;
    type No = Denied;

    fn decide(&self, ask: &Ask<'_>) -> Verdict {
        match ask.command {
            REVERT_COMMAND | WATCH_COMMAND => Ruling::Yes(Allowed::new()),
            c if FakeSource::locked(c, ask.record.unwrap_or_default()) => Ruling::No(LOCKED),
            _ => Ruling::Yes(Allowed::new()),
        }
    }
}

impl RightsRules for FakeRules {
    fn hidden(&self, _who: &Context, _record: &str, _field: &str) -> Option<HiddenReason> {
        None
    }
}
