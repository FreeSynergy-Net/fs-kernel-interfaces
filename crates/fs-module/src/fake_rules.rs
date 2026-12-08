//! `FakeRules`: the rights of the fake, apart from its effect, and what the fake offers per kind of command.
//!
//! Pattern: Strategy (test variant of `RightsRules`) - the rule itself is `FakeSource::locked`, the same the level 1 server asks.

use fs_interfaces::module::{
    Ask, Context, HiddenReason, REVERT_COMMAND, RightsRules, Verdict, WATCH_COMMAND,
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

impl RightsRules for FakeRules {
    fn may(&self, ask: &Ask<'_>) -> Verdict {
        match ask.command {
            REVERT_COMMAND | WATCH_COMMAND => Verdict::Allow,
            c if FakeSource::locked(c, ask.record.unwrap_or_default()) => Verdict::deny("locked"),
            _ => Verdict::Allow,
        }
    }

    fn hidden(&self, _who: &Context, _record: &str, _field: &str) -> Option<HiddenReason> {
        None
    }
}
