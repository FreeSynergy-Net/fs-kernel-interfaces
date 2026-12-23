//! The edge goes one way: fs-kernel-llm depends on fs-kernel-interfaces, and no other crate of the workspace depends on it
//! (except planned adapters, listed here and nowhere else).
//!
//! Pattern: Specification test (reads the manifests of the workspace).

use std::fs;
use std::path::{Path, PathBuf};

/// Crates of THIS workspace that may depend on `fs-kernel-llm`. The adapters (`fs-lib-llm-*`) live in other repositories; none yet.
const PLANNED_ADAPTERS: &[&str] = &[];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn members() -> Vec<PathBuf> {
    let manifest = fs::read_to_string(root().join("Cargo.toml")).expect("workspace manifest");
    let line = manifest
        .lines()
        .find(|l| l.starts_with("members"))
        .expect("members");
    let mut dirs = Vec::new();
    for entry in line.split('"').skip(1).step_by(2) {
        if let Some(parent) = entry.strip_suffix("/*") {
            let all = fs::read_dir(root().join(parent)).expect("a members directory");
            dirs.extend(all.map(|e| e.expect("entry").path()));
        } else {
            dirs.push(root().join(entry));
        }
    }
    dirs
}

/// Whether a manifest names `fs-kernel-llm` as a dependency (any table, any form).
fn depends_on_llm(manifest: &str) -> bool {
    manifest.lines().any(|l| {
        let l = l.trim_start();
        l.starts_with("fs-kernel-llm ")
            || l.starts_with("fs-kernel-llm=")
            || l.starts_with("\"fs-kernel-llm\"")
    })
}

fn package_name(manifest: &str) -> Option<String> {
    manifest.lines().find_map(|l| {
        l.trim()
            .strip_prefix("name = \"")?
            .strip_suffix('"')
            .map(str::to_owned)
    })
}

#[test]
fn no_crate_depends_on_the_language_model_contract_except_planned_adapters() {
    let mut seen = 0;
    for dir in members() {
        let Ok(manifest) = fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        seen += 1;
        let name = package_name(&manifest).unwrap_or_default();
        if name == "fs-kernel-llm" || PLANNED_ADAPTERS.contains(&name.as_str()) {
            continue;
        }
        assert!(
            !depends_on_llm(&manifest),
            "{name} depends on fs-kernel-llm: the edge must go the other way"
        );
    }
    assert!(seen > 10, "only {seen} manifests were read");
}

#[test]
fn the_detector_sees_a_dependency() {
    // A mutant of the row: a manifest that names the crate must be seen, in each of the written forms.
    assert!(depends_on_llm(
        "[dependencies]\nfs-kernel-llm = { path = \"../fs-kernel-llm\" }\n"
    ));
    assert!(depends_on_llm(
        "[dev-dependencies]\nfs-kernel-llm = \"0.1\"\n"
    ));
    assert!(depends_on_llm(
        "[dependencies]\nfs-kernel-llm={ version = \"0.1\" }\n"
    ));
    assert!(!depends_on_llm(
        "[dependencies]\nfs-kernel-interfaces = \"0.9\"\n"
    ));
}

#[test]
fn the_contract_depends_on_the_interfaces_crate() {
    let own =
        fs::read_to_string(root().join("crates/fs-kernel-llm/Cargo.toml")).expect("own manifest");
    assert!(own.lines().any(|l| l.starts_with("fs-kernel-interfaces ")));
}
