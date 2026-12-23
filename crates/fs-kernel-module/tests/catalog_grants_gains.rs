//! The kit rows of `gains` of a grant: only commands of the same document and the same kind; the JSON and the sheet reader agree.
//!
//! Pattern: Specification (one case per promise; both readers feed the one check).

use fs_kernel_module::{ModuleCatalog, read_sheet};
use serde_json::{Value, json};

const SAMPLE: &str = include_str!("data/catalog-sample.json");

fn sample() -> Value {
    serde_json::from_str(SAMPLE).unwrap()
}

/// The sample with `edit` applied, refused: the code and the path.
fn refused(edit: impl Fn(&mut Value)) -> (&'static str, String) {
    let mut v = sample();
    edit(&mut v);
    let said = ModuleCatalog::parse(&v.to_string()).expect_err("refused");
    (said.code, said.path)
}

fn grant(v: &mut Value, grant: &Value) {
    v["commands"][0]["grants"] = json!([grant]);
}

const SHEET: &str = r#"
module = "shelf"
contract = "own-contract"
contract_version = "0.1.0"
commands = [
  { capability = "book.read", object = "Book", activity = "Read" },
  { capability = "book.lend", object = "Book", activity = "Update", grants = [ { field = "borrower", gains = ["book.read"] } ] },
]
[[kinds]]
kind = "book"
object = "Book"
extends = ["Object"]
field = [
  { name = "borrower", basic = "reference", target = "Person", label = "book.borrower" },
  { name = "title", basic = "text", label = "book.title" },
]
"#;

#[test]
fn a_gain_must_be_a_command_of_this_document_and_this_kind() {
    // another module's key, an undeclared key of the own module, a command declared on another kind
    for gain in ["vault.read", "tasks.missing", "notes.read"] {
        let got = refused(|v| {
            let mut other = v["commands"][2].clone();
            other["capability"] = "notes.read".into();
            other["object"] = "Note".into();
            v["commands"].as_array_mut().unwrap().push(other);
            grant(
                v,
                &json!({ "field": "maintainer", "gains": ["tasks.list", gain] }),
            );
        });
        assert_eq!(
            got,
            (
                "catalog-grant-unknown-gain",
                "commands[0].grants[0].gains[1]".to_owned()
            ),
            "{gain}"
        );
    }
}

#[test]
fn a_gain_of_the_same_kind_is_accepted_even_the_command_itself() {
    // `tasks.update` grants itself (and `tasks.sync`): delegation of the editing command
    let mut v = sample();
    grant(
        &mut v,
        &json!({ "field": "maintainer", "gains": ["tasks.update", "tasks.sync"] }),
    );
    assert!(ModuleCatalog::parse(&v.to_string()).is_ok());
}

#[test]
fn the_sheet_refuses_a_gain_of_another_kind_too() {
    let text = SHEET.replace(
        "{ capability = \"book.read\", object = \"Book\", activity = \"Read\" },",
        "{ capability = \"book.read\", object = \"Book\", activity = \"Read\" },\n  { capability = \"cd.play\", object = \"Disc\", activity = \"Read\" },",
    )
    .replace("gains = [\"book.read\"] }", "gains = [\"cd.play\"] }");
    assert_eq!(read_sheet(&text).expect_err("refused").code, "sheet-read");
}

/// A kind `Gadget` that extends `Base` (in the document) or `Object` (published); `grant_field` is the field a grant names.
fn inherited_case(extends: &str, grant_field: &str, parent_in_document: bool) -> Value {
    let mut v = sample();
    let mut kind = v["kinds"][0].clone();
    kind["kind"] = "gadget".into();
    kind["object"] = "Gadget".into();
    kind["extends"] = json!([extends]);
    kind["fields"] = json!([{ "basic": "text", "label": "gadget.name", "name": "name" }]);
    let mut kinds = vec![kind];
    if parent_in_document {
        let mut base = v["kinds"][0].clone();
        base["kind"] = "base".into();
        base["object"] = "Base".into();
        base["extends"] = json!([]);
        base["fields"] = json!([{ "basic": "reference", "label": "base.owner", "name": "owner", "target": "Person" }]);
        kinds.push(base);
    }
    v["kinds"].as_array_mut().unwrap().extend(kinds);
    for c in v["commands"].as_array_mut().unwrap() {
        c["object"] = "Gadget".into();
    }
    grant(
        &mut v,
        &json!({ "field": grant_field, "gains": ["tasks.list"] }),
    );
    v
}

fn as_sheet(v: &Value) -> String {
    let head = "module = \"shelf\"\ncontract = \"own-contract\"\ncontract_version = \"0.1.0\"\ncommands = [\n  { capability = \"tasks.update\", object = \"Gadget\", activity = \"Update\", grants = [ { field = \"FIELD\", gains = [\"tasks.list\"] } ] },\n  { capability = \"tasks.list\", object = \"Gadget\", activity = \"Read\" },\n]\n";
    let rows: Vec<String> = ["Base", "Gadget"]
        .iter()
        .filter_map(|name| v["kinds"].as_array()?.iter().find(|k| k["object"] == *name))
        .map(|k| {
            let fields: Vec<String> = k["fields"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| {
                    let target = f
                        .get("target")
                        .map_or(String::new(), |t| format!(", target = {t}"));
                    format!(
                        "{{ name = {}, basic = {}, label = {}{target} }}",
                        f["name"], f["basic"], f["label"]
                    )
                })
                .collect();
            format!(
                "[[kinds]]\nkind = {}\nobject = {}\nextends = {}\nfield = [{}]\n",
                k["kind"],
                k["object"],
                k["extends"],
                fields.join(", ")
            )
        })
        .collect();
    format!("{head}{}", rows.concat())
}

#[test]
fn json_and_sheet_agree_on_inherited_fields() {
    // (extends, parent in the document, field named, accepted)
    let table = [
        ("Base", true, "owner", true),
        ("Base", true, "name", false),
        ("Base", true, "ghost", false),
        ("Object", false, "id", false),
        ("Object", false, "name", false),
        ("Object", false, "ghost", false),
    ];
    for (extends, in_document, field, accepted) in table {
        let v = inherited_case(extends, field, in_document);
        let json = ModuleCatalog::parse(&v.to_string());
        let sheet = read_sheet(&as_sheet(&v).replace("FIELD", field));
        assert_eq!(json.is_ok(), accepted, "json {extends} {field}");
        assert_eq!(sheet.is_ok(), accepted, "sheet {extends} {field}");
        if !accepted {
            assert_eq!(sheet.expect_err("refused").code, "sheet-read", "{field}");
        }
    }
}
