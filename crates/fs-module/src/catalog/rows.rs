//! The commands and kinds of an already parsed document, for the sheet reader (`commands.toml` turned into the same JSON tree).
//!
//! Pattern: Adapter (the sheet's rows go through the SAME typed readers as `catalog/commands.json`; there is no second reader of a command or a kind).

use super::command::CatalogCommand;
use super::kind::CatalogKind;
use super::parse::Obj;
use super::problem::CatalogProblem;
use serde_json::Value;

/// The commands of `root` (`commands`, required).
pub(crate) fn commands_in(root: &Value) -> Result<Vec<CatalogCommand>, CatalogProblem> {
    let mut o = Obj::of(root, "")?;
    o.need("commands")?;
    o.rows("commands", CatalogCommand::read)
}

/// The kinds of `root` (`kinds`, may be missing). A sheet row says its own `field` rows; they are resolved elsewhere (into `fields`), so they are not read here.
pub(crate) fn kinds_in(root: &Value) -> Result<Vec<CatalogKind>, CatalogProblem> {
    let mut o = Obj::of(root, "")?;
    o.rows("kinds", |row, path| {
        let mut row = row.clone();
        if let Some(map) = row.as_object_mut() {
            map.remove("field");
        }
        CatalogKind::read(&row, path)
    })
}
