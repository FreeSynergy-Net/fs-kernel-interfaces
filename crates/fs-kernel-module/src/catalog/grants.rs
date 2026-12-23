//! `grants` of a command: which person field, once filled, opens which commands to the person it names.
//!
//! Pattern: Value Object (parse once at the edge) + Specification (the one check of a grant against the fields of the command's kind).
//! SECURITY key: every word is typed, an unknown key is refused with its path. A grant is NOT a right word: rights stay named rules asked
//! per command key; `gains` only lists the commands the grant opens.

use super::parse::{Obj, at_index, put};
use super::problem::CatalogProblem;
use crate::catalog::CatalogCommand;
use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_types::{BasicType, CheckedName, PartName, PersonArt};
use serde_json::{Map, Value};

/// One grant of a command: the person named by `field` gains the commands of `gains`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogGrant {
    /// The field of the command's kind that names the person (a reference to a person, group or organisation).
    pub field: PartName,
    /// The commands the grant opens to that person; at least one, none twice.
    pub gains: Vec<CommandKey>,
}

impl CatalogGrant {
    pub(crate) fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        let mut o = Obj::of(value, path)?;
        let field = o.need_word("field", |t| PartName::parse(t).ok())?;
        let gains = o.words("gains", |t| CommandKey::parse(t).ok())?;
        if gains.is_empty()
            || gains
                .iter()
                .enumerate()
                .any(|(i, k)| gains[..i].contains(k))
        {
            return Err(o.bad("gains"));
        }
        o.finish()?;
        Ok(Self { field, gains })
    }

    pub(crate) fn to_value(&self) -> Value {
        let mut m = Map::new();
        put(&mut m, "field", self.field.as_str());
        put(
            &mut m,
            "gains",
            self.gains
                .iter()
                .map(CommandKey::as_str)
                .collect::<Vec<_>>(),
        );
        Value::Object(m)
    }
}

/// `grants` of one command: each field at most once.
pub(crate) fn read_grants(o: &mut Obj<'_>) -> Result<Vec<CatalogGrant>, CatalogProblem> {
    let grants = o.rows("grants", CatalogGrant::read)?;
    match grants
        .iter()
        .enumerate()
        .find(|(i, g)| grants[..*i].iter().any(|h| h.field == g.field))
    {
        Some((i, _)) => Err(CatalogProblem::new(
            "catalog-bad-value",
            format!("{}[{i}]", o.at("grants")),
        )),
        None => Ok(grants),
    }
}

/// What the grant check needs to know of one field of a kind.
pub(crate) struct FieldFact<'a> {
    pub(crate) name: &'a str,
    pub(crate) basic: BasicType,
    pub(crate) target: &'a str,
}

impl FieldFact<'_> {
    /// The model has no mark for a grant field yet; the narrowest honest rule: a reference to a person, group, organisation or profile
    /// (the words of `PersonArt`, case folded: the kind names are `Person`, `Group` ...).
    fn names_a_person(&self) -> bool {
        self.basic == BasicType::Reference
            && PersonArt::from_word(&self.target.to_ascii_lowercase()).is_some()
    }
}

/// Checks every grant of `commands` against the fields of its command's `object` kind. `fields_of(object)` gives the fields of the kind
/// of that name (inherited ones included), `None` when the document holds no such kind (a grant then has nothing to name: refused).
///
/// # Errors
/// `catalog-grant-unknown-field`: the kind is not in the document or has no such field. `catalog-grant-not-person-field`: the field is no
/// reference to a person. `catalog-grant-unknown-gain`: a `gains` key is no command of the same document whose `object` is the kind of the
/// granting command (a grant opens commands on its own record only, never another module's command or another kind's).
pub(crate) fn check_grants<'a>(
    commands: &[CatalogCommand],
    fields_of: impl Fn(&str) -> Option<Vec<FieldFact<'a>>>,
) -> Result<(), CatalogProblem> {
    for (i, command) in commands.iter().enumerate() {
        if command.grants.is_empty() {
            continue;
        }
        let fields = fields_of(command.object.as_str());
        for (j, grant) in command.grants.iter().enumerate() {
            let path = format!(
                "{}.field",
                at_index(&at_index("", "commands", i), "grants", j)
            );
            let fact = fields
                .iter()
                .flatten()
                .find(|f| f.name == grant.field.as_str());
            match fact {
                None => return Err(CatalogProblem::new("catalog-grant-unknown-field", path)),
                Some(f) if !f.names_a_person() => {
                    return Err(CatalogProblem::new("catalog-grant-not-person-field", path));
                }
                Some(_) => {}
            }
            for (k, gain) in grant.gains.iter().enumerate() {
                if !commands
                    .iter()
                    .any(|c| c.capability == *gain && c.object == command.object)
                {
                    return Err(CatalogProblem::new(
                        "catalog-grant-unknown-gain",
                        format!(
                            "{}.gains[{k}]",
                            at_index(&at_index("", "commands", i), "grants", j)
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}
