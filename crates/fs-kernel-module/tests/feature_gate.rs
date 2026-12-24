//! The product half of this crate builds without its test half, and no crate of this workspace ships the fakes.
//!
//! Pattern: Specification (rules over the manifests, as text).

use std::path::Path;

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// The lines of the table `name`, comments left out.
fn table<'a>(manifest: &'a str, name: &str) -> Vec<&'a str> {
    manifest
        .lines()
        .skip_while(|line| *line != name)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

#[test]
fn no_feature_is_on_by_default_and_the_test_half_brings_its_own_dependencies() {
    let manifest = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"));
    let features = table(&manifest, "[features]");
    assert_ne!(features, [] as [&str; 0]);
    assert!(!features.iter().any(|line| line.starts_with("default")));
    let normal = table(&manifest, "[dependencies]");
    for name in ["tokio", "capnp", "capnp-rpc", "fs-jscalendar"] {
        let line = normal
            .iter()
            .find(|line| line.starts_with(&format!("{name} =")))
            .unwrap();
        assert!(line.contains("optional = true"), "{name} is not optional");
    }
}

#[test]
fn the_fakes_and_the_suite_stand_behind_their_feature() {
    let lib = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs"));
    let lines: Vec<&str> = lib.lines().collect();
    let mut gated = 0;
    for (at, line) in lines.iter().enumerate() {
        let name = line.trim_start_matches("pub ").strip_prefix("mod ");
        let wanted = match name.map(|n| n.trim_end_matches(';')) {
            Some(n) if n.starts_with("fake") => "fake",
            Some(
                "conformance" | "condition_kit" | "fixture" | "people_only_case" | "tree_case"
                | "value_kind_fake",
            ) => "conformance",
            _ => continue,
        };
        assert_eq!(
            lines[at - 1],
            format!("#[cfg(feature = \"{wanted}\")]"),
            "{line}"
        );
        gated += 1;
    }
    assert!(gated >= 17, "only {gated} gated modules found");
}

#[test]
fn no_crate_of_this_workspace_ships_the_fakes() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for entry in std::fs::read_dir(crates).unwrap() {
        let manifest = entry.unwrap().path().join("Cargo.toml");
        if !manifest.exists() {
            continue; // `pointers/` only holds members (one level down), it has no manifest of its own
        }
        let text = read(&manifest);
        let mut section = "";
        for line in text.lines() {
            if line.starts_with('[') {
                section = line;
            }
            let ships = !section.contains("dev-dependencies")
                && line.starts_with("fs-kernel-module")
                && line.contains("\"fake\"");
            assert!(!ships, "{}: {line}", manifest.display());
        }
    }
}
