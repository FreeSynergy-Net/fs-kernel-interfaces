//! The kit row "say `field`": a parameter that sets a stored fact names the type field it sets.
//!
//! Pattern: Specification (one check, run by every module's own test) - three names stand for one fact (type field `allDay`, form
//! channel and command parameter `all-day`); each keeps its spelling, and ONE declared word connects parameter and field
//! (`Param::field`). Nothing is matched by rewriting a spelling anywhere else: the folding below lives ONLY in this check, to find
//! the parameter that forgot to say it.

use crate::declared::DeclaredCommand;
use fs_interfaces::object::CommandKey;

/// One parameter that looks like a type field of its command's kind and does not say so.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct UnsaidField {
    /// The command key.
    pub command: CommandKey,
    /// The parameter.
    pub param: String,
    /// The type field it resembles: what `field` should say.
    pub field: String,
}

/// A name without hyphens, underscores and case: `all-day`, `all_day` and `allDay` fold to the same text.
fn folded(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '-' | '_'))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Every parameter WITHOUT `field` whose name, folded, equals a type field of the command's kind (`object`) while its
/// spelling differs. `fields_of(kind)` gives the type fields of a kind (from the module's type description). A parameter
/// spelled exactly like the field needs no `field`; a carried parameter is no stored fact and is skipped; a command without `object` is not this row's business
/// ([`crate::declaration`] refuses it). Empty = green.
#[must_use]
pub fn check_param_fields(
    commands: &[DeclaredCommand],
    fields_of: impl Fn(&str) -> Vec<String>,
) -> Vec<UnsaidField> {
    let mut found = Vec::new();
    for command in commands {
        let Some(kind) = command.object.as_deref() else {
            continue;
        };
        let fields = fields_of(kind);
        for param in command
            .params
            .iter()
            .filter(|p| p.field.is_none() && !p.is_carried())
        {
            let hit = fields
                .iter()
                .find(|f| **f != param.name && folded(f) == folded(&param.name));
            if let Some(field) = hit {
                found.push(UnsaidField {
                    command: command.key.clone(),
                    param: param.name.clone(),
                    field: field.clone(),
                });
            }
        }
    }
    found
}
