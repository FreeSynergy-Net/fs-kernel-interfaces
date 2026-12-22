//! The checks of a sheet that need the function sets: what the sets a kind joined state decides which words the host offers for it, so a sheet may only declare away, or give an old key to, a word that is really there.
//!
//! Pattern: Specification (one pure function over the kinds and commands of a [`Sheet`] and the data of `FunctionSets`). Rule of the house: offer or declare away, never silent: every function of a joined set is offered by the host (generated) unless the kind declares it away with a reason.

use super::model::SheetKind;
use super::problem::SheetProblem;
use crate::declared::DeclaredCommand;
use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_interfaces::object::{CheckedName, CommandKey};
use std::collections::BTreeSet;

fn refuse(code: &'static str, about: String) -> SheetProblem {
    SheetProblem::new(code, about)
}

/// The words the kind offers by its joined sets (before anything is declared away).
fn joined_words(kind: &SheetKind, sets: &FunctionSets) -> Result<BTreeSet<String>, SheetProblem> {
    let mut words = BTreeSet::new();
    for joined in &kind.declared.sets {
        let here = format!("{}: {}", kind.declared.kind, joined.name);
        let set = sets
            .get(&joined.name)
            .ok_or_else(|| refuse("sheet-set-unknown", here.clone()))?;
        if joined.version == 0 || joined.version > set.version {
            return Err(refuse("sheet-set-version-unknown", here));
        }
        words.extend(
            sets.stated_of(&joined.name, joined.version)
                .into_iter()
                .map(|(_, f)| f.word.clone()),
        );
    }
    Ok(words)
}

/// Checks the kinds against the sets they joined.
///
/// - `sheet-set-unknown`, `sheet-set-version-unknown`: a joined set that is not in the list, or a version it has not.
/// - `sheet-absent-unknown`: declared away, but no function of a joined set.
/// - `sheet-absent-no-reason`: declared away without a reason.
/// - `sheet-absent-both`: declared away AND a `[[commands]]` row for it.
/// - `sheet-old-key-word`: an old key for a word the kind does not offer.
/// - `sheet-old-key-primary`: an old key that equals the primary key `<kind>.<word>` of any word the kind has, or a `[[commands]]` capability (it would serve two things).
///
/// # Errors
/// The first breach, as a [`SheetProblem`].
pub(crate) fn check_against_sets(
    kinds: &[SheetKind],
    commands: &[DeclaredCommand],
    sets: &FunctionSets,
) -> Result<(), SheetProblem> {
    for kind in kinds {
        let key = &kind.declared.kind;
        let has = joined_words(kind, sets)?;
        let is_command = |word: &str| {
            CommandKey::of(key, word)
                .ok()
                .is_some_and(|k| commands.iter().any(|c| c.key == k))
        };
        for absent in &kind.declared.absent {
            let here = format!("{key}.{}", absent.function);
            if !has.contains(&absent.function) {
                return Err(refuse("sheet-absent-unknown", here));
            }
            if absent.reason.trim().is_empty() {
                return Err(refuse("sheet-absent-no-reason", here));
            }
            if is_command(&absent.function) {
                return Err(refuse("sheet-absent-both", here));
            }
        }
        let offered: Vec<&String> = has
            .iter()
            .filter(|w| !kind.declared.absent.iter().any(|a| &a.function == *w))
            .collect();
        for old in &kind.old_keys {
            let here = format!("{key}: {}", old.key);
            if !offered.iter().any(|w| w.as_str() == old.word.as_str()) {
                return Err(refuse("sheet-old-key-word", here));
            }
            let primary = has
                .iter()
                .any(|w| CommandKey::of(key, w).ok().is_some_and(|k| k == old.key));
            if primary || commands.iter().any(|c| c.key == old.key) {
                return Err(refuse("sheet-old-key-primary", here));
            }
        }
    }
    Ok(())
}
