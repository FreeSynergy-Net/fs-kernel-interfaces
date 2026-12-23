//! Test support: the old partial `commands.json` texts of these tests get the four header words a catalog needs, then go through the ONE typed reader.
#![allow(dead_code)]

use fs_kernel_interfaces::object::{CheckedName, CommandKey};
use fs_kernel_module::{CatalogProblem, CommandKind, DeclaredCommand, DeclaredKind, ModuleCatalog};
use serde_json::{Value, json};

/// The text with the header a catalog needs filled in where the test did not say it.
pub fn whole(text: &str) -> String {
    whole_with(text, true)
}

/// As [`whole`]; `fill_commands` says whether a command without `object` and `activity` gets them.
pub fn whole_with(text: &str, fill_commands: bool) -> String {
    let Ok(Value::Object(mut map)) = serde_json::from_str::<Value>(text) else {
        return text.to_owned();
    };
    if let (true, Some(Value::Array(commands))) = (fill_commands, map.get_mut("commands")) {
        for command in commands.iter_mut().filter_map(Value::as_object_mut) {
            command.entry("object").or_insert(json!("Thing"));
            command.entry("activity").or_insert(json!("Create"));
        }
    }
    for (key, value) in [
        ("catalog_version", json!("1.0.0")),
        ("module", json!("demo")),
        ("contract", json!("module_v1")),
        ("contract_version", json!("0.9.0")),
        ("commands", json!([])),
    ] {
        map.entry(key).or_insert(value);
    }
    Value::Object(map).to_string()
}

pub fn catalog(text: &str) -> Result<ModuleCatalog, CatalogProblem> {
    ModuleCatalog::parse(&whole(text))
}

pub fn read_commands(
    text: &str,
    kind_of: impl Fn(&str) -> CommandKind,
) -> Result<Vec<DeclaredCommand>, CatalogProblem> {
    catalog(text).map(|c| c.declared_commands(|key: &CommandKey| kind_of(key.as_str())))
}

pub fn read_kinds(text: &str) -> Result<Vec<DeclaredKind>, CatalogProblem> {
    catalog(text).map(|c| c.declared_kinds())
}

pub fn read_rights(text: &str) -> Result<Option<String>, CatalogProblem> {
    catalog(text).map(|c| c.rights.map(|r| r.to_string()))
}

/// The catalog of `text` with the header filled in and NOTHING else (a command lacking `object` or `activity` stays lacking).
pub fn catalog_exact(text: &str) -> Result<ModuleCatalog, CatalogProblem> {
    ModuleCatalog::parse(&whole_with(text, false))
}
