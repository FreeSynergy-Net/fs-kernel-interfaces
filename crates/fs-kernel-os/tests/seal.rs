//! The seal of the link (decision Q92, S1 to S3): a `Caller` is made only by the readers inside `src/link/`.
//!
//! Pattern: Test (a source row): the constructor is `pub(in crate::link)`, and the compiler already refuses a call from outside
//! the module; this row keeps the SHAPE true, so a later "small helper" in another file of the crate cannot open the seal by
//! widening the visibility or building the struct by hand.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("the source folder can be read") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

fn sources() -> Vec<(PathBuf, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    files
        .into_iter()
        .map(|p| {
            let text = fs::read_to_string(&p).expect("a source file is text");
            (p, text)
        })
        .collect()
}

fn outside_link(path: &Path) -> bool {
    !path.components().any(|c| c.as_os_str() == "link")
}

#[test]
fn a_caller_is_built_nowhere_outside_the_link_module() {
    for (path, text) in sources().iter().filter(|(p, _)| outside_link(p)) {
        for needle in [
            "Caller::new(",
            "Caller::made_up(",
            "Caller {",
            ".with_pid(",
            ".with_peer_image(",
            ".with_connected_at(",
        ] {
            assert!(
                !text.contains(needle),
                "{} builds a Caller ({needle}) outside src/link/",
                path.display()
            );
        }
    }
}

#[test]
fn no_setter_or_constructor_of_the_caller_is_visible_beyond_the_link_module() {
    let caller = sources()
        .into_iter()
        .find(|(p, _)| p.ends_with("link/caller.rs"))
        .expect("the caller lives in src/link/caller.rs")
        .1;
    for line in caller.lines().filter(|l| {
        l.contains("fn new(")
            || l.contains("fn with_pid(")
            || l.contains("fn with_connected_at(")
            || l.contains("fn with_peer_image(")
    }) {
        assert!(
            line.contains("pub(in crate::link)"),
            "a constructor or setter is wider than the link module: {line}"
        );
    }
}

#[test]
fn the_fake_constructor_is_behind_the_feature_fake_only() {
    let caller = sources()
        .into_iter()
        .find(|(p, _)| p.ends_with("link/caller.rs"))
        .expect("the caller lives in src/link/caller.rs")
        .1;
    let at = caller
        .find("pub fn made_up(")
        .expect("made_up exists for the tests");
    let before = &caller[..at];
    let attribute = before
        .rfind("#[cfg(feature = \"fake\")]")
        .expect("made_up is gated");
    assert!(
        before[attribute..].lines().count() <= 4,
        "the gate `#[cfg(feature = \"fake\")]` must sit right on `made_up`"
    );
}

#[test]
fn the_kit_mint_of_a_trusted_program_is_behind_the_feature_kit_only() {
    let trusted = sources()
        .into_iter()
        .find(|(p, _)| p.ends_with("src/trusted.rs"))
        .expect("trusted.rs")
        .1;
    let at = trusted
        .find("pub fn made_up_for_kit(")
        .expect("the kit mint exists for the tests of families");
    let before = &trusted[..at];
    let gate = before
        .rfind("#[cfg(feature = \"kit\")]")
        .expect("the kit mint is gated");
    assert!(
        before[gate..].lines().count() <= 4,
        "the gate must sit right on `made_up_for_kit`"
    );
    // and no other file mints a TrustedProgram: the constructor is crate-private and called only by `prove.rs` and the kit mint
    for (path, text) in sources() {
        if path.ends_with("prove.rs") || path.ends_with("trusted.rs") {
            continue;
        }
        assert!(
            !text.contains("TrustedProgram::new("),
            "{} calls the crate-private constructor",
            path.display()
        );
    }
}
