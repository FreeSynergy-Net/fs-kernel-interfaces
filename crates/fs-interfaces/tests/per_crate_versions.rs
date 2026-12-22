//! Pattern: Specification - the rows of Fable move 5c: every crate of this workspace has its OWN version and its OWN CHANGELOG.
//!
//! RED FIRST: on a lockstep workspace (`version.workspace = true`) rows 1 to 4 fail; the commits of the move make them green one by one.
//! The baseline (the last lockstep release every crate starts from) is data: `data/lockstep-baseline.txt` at the repo root.
//! The 8 generated pointer crates (`crates/pointers/*`) are frozen (fixed version, `publish = false`, row 8) and are deleted at the close of move 6.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The member crates (not the pointers): `crates/<dir>` with its `Cargo.toml` text.
fn crates() -> Vec<(String, PathBuf, String)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root().join("crates")).expect("crates/") {
        let dir = entry.expect("entry").path();
        let manifest = dir.join("Cargo.toml");
        if dir.file_name().is_some_and(|n| n == "pointers") || !manifest.is_file() {
            continue;
        }
        let name = dir
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        found.push((name, dir, fs::read_to_string(manifest).expect("manifest")));
    }
    found.sort();
    found
}

fn publishable(manifest: &str) -> bool {
    !manifest.lines().any(|l| l.trim() == "publish = false")
}

/// True when the crate's own `version` still follows the workspace (`rust-version.workspace` is not that).
fn follows_workspace(manifest: &str) -> bool {
    manifest
        .lines()
        .any(|l| l.trim_start().starts_with("version.workspace"))
}

fn triple(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.trim().trim_matches('"').split('.');
    let triple = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    parts.next().is_none().then_some(triple)
}

/// The `version = "x.y.z"` of the `[package]` table of a manifest.
fn own_version(manifest: &str) -> Option<(u64, u64, u64)> {
    let package = manifest
        .split("\n[")
        .find(|t| t.starts_with("package]") || t.starts_with("[package]"))?;
    package
        .lines()
        .find_map(|l| l.strip_prefix("version = "))
        .and_then(triple)
}

fn baseline() -> (u64, u64, u64) {
    triple(
        &fs::read_to_string(root().join("data/lockstep-baseline.txt"))
            .expect("data/lockstep-baseline.txt"),
    )
    .expect("x.y.z")
}

#[test]
fn row_1_no_crate_follows_the_workspace_version() {
    let root_manifest = fs::read_to_string(root().join("Cargo.toml")).expect("root manifest");
    let workspace_package = root_manifest
        .split("\n[")
        .find(|t| t.starts_with("workspace.package]"))
        .unwrap_or("");
    assert!(
        !workspace_package.lines().any(|l| l.starts_with("version")),
        "[workspace.package] still has a version"
    );
    for (name, _, manifest) in crates() {
        assert!(
            !follows_workspace(&manifest),
            "{name}: version.workspace = true (lockstep)"
        );
    }
}

#[test]
fn row_2_every_publishable_crate_has_its_own_changelog_with_the_baseline_line() {
    for (name, dir, manifest) in crates() {
        if !publishable(&manifest) {
            continue;
        }
        let text = fs::read_to_string(dir.join("CHANGELOG.md")).unwrap_or_default();
        // The release commit turns `## Unreleased` into `## <version>` (the chain's version step reads the first
        // heading); the next commit puts a new `## Unreleased` on top. So the first heading is one of the two.
        let own = own_version(&manifest).map(|(a, b, c)| format!("## {a}.{b}.{c}"));
        let first = text.lines().find(|l| l.starts_with("## "));
        assert!(
            first == Some("## Unreleased") || first == own.as_deref(),
            "{name}: the first CHANGELOG.md heading is neither `## Unreleased` nor the own version"
        );
        assert!(
            text.lines().any(|l| l.starts_with("Baseline: ")),
            "{name}: CHANGELOG.md has no `Baseline:` line"
        );
    }
}

#[test]
fn row_3_a_dependency_minimum_is_never_above_the_version_it_points_at() {
    let all = crates();
    for (name, _, manifest) in &all {
        for line in manifest
            .lines()
            .filter(|l| l.contains("path = \"../") && l.contains("version = \""))
        {
            let dir = line
                .split("path = \"../")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .expect("path");
            let minimum = line
                .split("version = \"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .and_then(triple)
                .expect("minimum");
            let target = all
                .iter()
                .find(|(d, _, _)| d == dir)
                .unwrap_or_else(|| panic!("{name}: no crate dir {dir}"));
            let actual = own_version(&target.2).unwrap_or_else(|| panic!("{dir}: no own version"));
            assert!(
                minimum <= actual,
                "{name}: asks {minimum:?} of {dir}, which is {actual:?}"
            );
        }
    }
}

#[test]
fn row_4_every_crate_version_is_at_least_the_lockstep_baseline() {
    for (name, _, manifest) in crates() {
        let version = own_version(&manifest).unwrap_or_else(|| panic!("{name}: no own version"));
        assert!(
            version >= baseline(),
            "{name}: {version:?} is below the baseline {:?}",
            baseline()
        );
    }
}

#[test]
fn row_5_the_root_changelog_is_frozen_at_the_baseline() {
    let text = fs::read_to_string(root().join("CHANGELOG.md")).expect("root CHANGELOG.md");
    for heading in text.lines().filter_map(|l| l.strip_prefix("## ")) {
        if let Some(version) = triple(heading) {
            assert!(
                version <= baseline(),
                "root CHANGELOG.md has a section above the baseline: {heading}"
            );
        }
    }
}

/// Row 8 (A1): the pointer crates are frozen: a fixed version and `publish = false`, so no release publishes one. Old stock: they are deleted at the close of move 6.
#[test]
fn row_8_the_pointer_crates_are_frozen_and_never_published() {
    for entry in fs::read_dir(root().join("crates/pointers")).expect("crates/pointers") {
        let dir = entry.expect("entry").path();
        let manifest = fs::read_to_string(dir.join("Cargo.toml")).expect("pointer manifest");
        let name = dir
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        assert!(
            !follows_workspace(&manifest),
            "{name}: follows the workspace version"
        );
        assert!(
            manifest.lines().any(|l| l.trim() == "publish = false"),
            "{name}: is not `publish = false`"
        );
        assert!(
            own_version(&manifest).is_some(),
            "{name}: has no fixed version"
        );
    }
}
