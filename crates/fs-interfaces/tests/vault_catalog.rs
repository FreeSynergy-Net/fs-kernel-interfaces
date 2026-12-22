//! The catalog reader of `vault.runs_with` against its kit, its problems, and two mutants.
//! Pattern: Strategy (a flawed reader replaces the standard one). Red when a mutant passes.
#![cfg(feature = "conformance")]

use fs_kernel_interfaces::vault::conformance::run_catalog_reader_conformance;
use fs_kernel_interfaces::vault::{
    AccessKind, CatalogProblem, CatalogReader, EntryKind, StandardCatalogReader, VaultSettings,
};
use fs_kernel_types::CheckedName;
use serde_json::{Value, json};

fn standard() -> StandardCatalogReader {
    StandardCatalogReader::new(VaultSettings::standard())
}

fn catalog(runs_with: &Value) -> Value {
    json!({ "module": "fs-module-broadcast", "vault": { "runs_with": runs_with } })
}

#[test]
fn the_standard_reader_passes_every_row() {
    let report = run_catalog_reader_conformance(&standard());
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 15,
        "only {} checks ran",
        report.checked()
    );
}

#[test]
fn a_good_catalog_resolves_a_runner() {
    let access = standard().access(
        &catalog(&json!(["stream-key"])),
        "runner",
        "fs-module-broadcast",
        "",
    );
    let want = EntryKind::parse("stream-key").expect("a kind");
    assert_eq!(access.runs_with(), [want]);
}

#[test]
fn every_refusal_has_its_problem_and_is_none() {
    let r = standard();
    let own = "fs-module-broadcast";
    let cases = [
        (catalog(&json!("stream-key")), own, CatalogProblem::NotAList),
        (catalog(&json!([1])), own, CatalogProblem::NotText),
        (
            catalog(&json!(["Bad Kind"])),
            own,
            CatalogProblem::UnknownEntryKind,
        ),
        (
            catalog(&json!(["a", "a"])),
            own,
            CatalogProblem::DoubledEntryKind,
        ),
        (
            catalog(&json!(["a"])),
            "fs-module-x",
            CatalogProblem::ForeignRunner,
        ),
        (
            json!({ "vault": { "runs_with": ["a"] } }),
            own,
            CatalogProblem::NoModule,
        ),
        (json!({ "module": 5 }), own, CatalogProblem::NoModule),
    ];
    for (c, package, problem) in cases {
        assert_eq!(r.try_access(&c, "runner", package, "").err(), Some(problem));
        assert_eq!(r.access(&c, "runner", package, ""), AccessKind::none());
    }
    assert_eq!(
        r.try_access(&catalog(&json!([])), "mystery", own, "").err(),
        Some(CatalogProblem::SpecRefused)
    );
}

/// Mutant: resolves a runner from any catalog, whatever module it names.
struct ForeignResolver(StandardCatalogReader);

impl CatalogReader for ForeignResolver {
    fn runs_with(&self, c: &Value) -> Result<Vec<EntryKind>, CatalogProblem> {
        self.0.runs_with(c)
    }
    fn try_access(
        &self,
        c: &Value,
        k: &str,
        p: &str,
        t: &str,
    ) -> Result<AccessKind, CatalogProblem> {
        let mut own = c.clone();
        own["module"] = json!(p);
        self.0.try_access(&own, k, p, t)
    }
}

/// Mutant: silently drops a bad entry and returns the rest.
struct Dropper(StandardCatalogReader);

impl CatalogReader for Dropper {
    fn runs_with(&self, c: &Value) -> Result<Vec<EntryKind>, CatalogProblem> {
        let list = c["vault"]["runs_with"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        Ok(list
            .iter()
            .filter_map(|v| v.as_str().and_then(|w| EntryKind::parse(w).ok()))
            .collect())
    }
    fn try_access(
        &self,
        c: &Value,
        k: &str,
        p: &str,
        t: &str,
    ) -> Result<AccessKind, CatalogProblem> {
        let access = self.0.try_access(&catalog(&json!([])), k, p, t)?;
        Ok(if access.key() == "runner" {
            access.resolved(self.runs_with(c)?)
        } else {
            access
        })
    }
}

#[test]
fn every_flawed_reader_turns_a_row_red() {
    let foreign = run_catalog_reader_conformance(&ForeignResolver(standard()));
    assert!(
        foreign.failed("C2 a runner of a foreign module is none"),
        "{:#?}",
        foreign.failures()
    );
    let dropper = run_catalog_reader_conformance(&Dropper(standard()));
    assert!(
        dropper.failed("C3 an unknown entry kind refuses the list"),
        "{:#?}",
        dropper.failures()
    );
    assert!(
        dropper.failed("C4 a non-text entry refuses the list"),
        "{:#?}",
        dropper.failures()
    );
}
