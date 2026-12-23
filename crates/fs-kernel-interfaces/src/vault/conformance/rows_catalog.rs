//! Rows C1 to C6: a catalog reader of `vault.runs_with` (the contract reader of the vault and of the blueprint check).
//!
//! Pattern: Template Method (a fixed list of rows over one [`CatalogReader`]). Every refusal row is negative: whatever is not `none` is red.

use fs_kernel_fixture_kit::Report;
use serde_json::{Value, json};

use crate::vault::{AccessKind, CatalogReader, EntryKind};
use fs_kernel_types::CheckedName;

const MODULE: &str = "fs-module-broadcast";

fn catalog(runs_with: &Value) -> Value {
    json!({ "module": MODULE, "vault": { "runs_with": runs_with } })
}

fn kinds(words: &[&str]) -> Vec<EntryKind> {
    words
        .iter()
        .map(|w| EntryKind::parse(w).expect("an entry kind"))
        .collect()
}

/// Run every row against `reader`.
pub fn run_catalog_reader_conformance(reader: &dyn CatalogReader) -> Report {
    let mut r = Report::default();
    let good = catalog(&json!(["stream-key", "api-key"]));
    let none = AccessKind::none();
    let runner = |c: &Value, package: &str| reader.access(c, "runner", package, "");

    let green = runner(&good, MODULE);
    r.ensure(
        green.key() == "runner",
        "C1 a runner of the own module resolves",
    );
    r.ensure(
        green.runs_with() == kinds(&["stream-key", "api-key"]).as_slice(),
        "C1 the runner carries the runs_with of ITS catalog",
    );
    r.ensure(
        reader.runs_with(&json!({ "module": MODULE })) == Ok(Vec::new()),
        "C1 no vault table is an empty list",
    );

    r.ensure(
        runner(&good, "fs-module-other") == none,
        "C2 a runner of a foreign module is none",
    );
    r.ensure(
        runner(&json!({ "vault": { "runs_with": ["api-key"] } }), MODULE) == none,
        "C2 a catalog without a module resolves no runner",
    );

    for (rule, list) in [
        (
            "C3 an unknown entry kind refuses the list",
            json!(["Not A Kind"]),
        ),
        (
            "C4 a non-text entry refuses the list",
            json!(["api-key", 7]),
        ),
        (
            "C5 a doubled entry kind refuses the list",
            json!(["api-key", "api-key"]),
        ),
        ("C4 a non-array value refuses the list", json!("api-key")),
    ] {
        let c = catalog(&list);
        r.ensure(reader.runs_with(&c).is_err(), rule);
        r.ensure(runner(&c, MODULE) == none, rule);
    }

    r.ensure(
        reader.access(&good, "no-such-kind", MODULE, "") == none,
        "C6 an unknown access kind is none",
    );
    r.ensure(
        reader.access(&good, "runner", MODULE, "a-part") == none,
        "C6 a runner with a part is none",
    );
    let field = reader.access(&good, "person-field", "fs-vaults", "vault-list");
    r.ensure(
        field.key() == "person-field",
        "C6 a person field passes the catalog untouched",
    );
    r
}
