//! What a kind says about its record rules and owned parts in `catalog/commands.json`, and the package's rights name.
//!
//! Pattern: Value Object + Adapter (JSON in, typed values out; the condition is the ONE flat path form of `ConditionSpec`, so a
//! sheet needs no tree syntax of its own). Per kind: `owned` (names of reference fields whose records go with their owner) and
//! `rules` (`word`, `says` = the NAME of the text object that gives the reason, `spec` = an object of `path: text` pairs read by
//! `ConditionSpec::from_args`). At the top: `rights`, the NAME of the rights rule of the whole module package. A sheet only NAMES a
//! rule, it never writes one. Deviation: none.

use fs_kernel_interfaces::object::ConditionSpec;
use fs_kernel_types::CommandWord;

/// A rule of one word of a kind: refuse unless `spec` holds, and say why with the text object `says`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeclaredRule {
    /// The function word the rule guards (`delete`, `update` ...).
    pub word: CommandWord,
    /// The name of the text object that says why the word was refused.
    pub says: String,
    /// The condition over the facts of the record.
    pub spec: ConditionSpec,
}
