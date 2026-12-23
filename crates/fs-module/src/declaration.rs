//! From the declared commands of a `catalog/commands.json` to the checked value a module hands its wrapper.
//!
//! Pattern: Factory Method (one way in) - a module reads its INSTALLED `commands.json` ([`crate::ModuleCatalog::parse`]) and makes its
//! [`Declaration`] here, once, at the start; it never fills a [`CommandFacts`] by hand, so the file stays the one source.

use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{CommandFacts, Declaration, DoorBlobLimits, Refusal};
use fs_kernel_interfaces::object::{CheckedName, KindName};

use crate::declared::{CommandKind, DeclaredCommand};

/// The declaration of `commands` (`ModuleRead::declared`).
///
/// # Errors
/// `bad-arguments`: a command without `object` or without `activity`, an `object` that is no kind name, a command on a set that says `expect: required`, and everything [`Declaration::of`] refuses (a key
/// twice, an empty activity). The declaration is refused as a whole: the module does not start.
#[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
pub fn declaration(commands: &[DeclaredCommand]) -> Result<Declaration, Refusal> {
    let facts = commands
        .iter()
        .map(|c| {
            let object = said(c.key.as_str(), "object", c.object.as_deref())?;
            let activity = said(c.key.as_str(), "activity", c.activity.as_deref())?;
            let kind = KindName::parse(object).map_err(|_| {
                Refusal::saying(
                    &kinds::BAD_ARGUMENTS,
                    &format!("command `{}`: `object` is no kind name", c.key),
                )
            })?;
            let mut facts = CommandFacts::new(c.key.clone(), kind, activity);
            if c.human_only {
                facts = facts.for_people_only();
            }
            if c.seat_only {
                facts = facts.for_module_seats_only();
            }
            if let Some(word) = &c.reads {
                facts = facts.reading(word);
            }
            if c.import {
                facts = facts.for_import();
            }
            if c.expect.is_required() && c.kind != CommandKind::Record {
                return Err(Refusal::saying(
                    &kinds::BAD_ARGUMENTS,
                    &format!(
                        "command `{}`: `expect: required` is for a command on one record, not on a set",
                        c.key
                    ),
                ));
            }
            if let Some(blob) = c.blob {
                facts = facts.with_blob(blob);
            }
            for param in &c.params {
                if let Some(kind_in) = &param.sees {
                    if !c.params.iter().any(|p| p.name == *kind_in) {
                        return Err(Refusal::saying(
                            &kinds::BAD_ARGUMENTS,
                            &format!(
                                "command `{}`: `sees` of `{}` names no parameter of the command",
                                c.key, param.name
                            ),
                        ));
                    }
                    facts = facts.seeing(&param.name, kind_in);
                }
            }
            Ok(facts)
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Declaration::of(facts)
}

/// The declaration of `commands` for a door with the door-wide `door` limits: as [`declaration`], and a command that declares a `blob`
/// above them is refused at sheet read (never clamped; a declaration below them wins, a command without `blob` keeps the door-wide limits).
///
/// # Errors
/// Everything [`declaration`] refuses, and `bad-arguments`: a `blob` above the door-wide ceiling.
#[allow(clippy::result_large_err)]
pub fn declaration_within(
    commands: &[DeclaredCommand],
    door: &DoorBlobLimits,
) -> Result<Declaration, Refusal> {
    declaration(commands)?.within(door)
}

/// The word a command must declare, or the refusal that names what is missing.
#[allow(clippy::result_large_err)]
fn said<'a>(key: &str, name: &str, word: Option<&'a str>) -> Result<&'a str, Refusal> {
    word.ok_or_else(|| {
        Refusal::saying(
            &kinds::BAD_ARGUMENTS,
            &format!("command `{key}` declares no `{name}`"),
        )
    })
}
