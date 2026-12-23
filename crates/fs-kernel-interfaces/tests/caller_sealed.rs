//! The measured facts of a caller are sealed: `Caller::Connection` holds the ONE type `fs_kernel_os::link::Caller`, whose maker is not public, so nobody
//! outside the transport can make a person's uid up. The only way to make one is the feature `fake` of the way port, and a release tree has no `fake`.
//!
//! Pattern: Gate test (the dependency tree with its features is read by the same cargo that runs the tests). The `compile_fail` rows are the doctests
//! of `module/context.rs` (each asserts its own rustc error).

use std::process::Command;

fn tree(features: &[&str]) -> String {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "tree",
            "-p",
            "fs-kernel-interfaces",
            "--offline",
            "-e",
            "normal,build",
            "--prefix",
            "none",
            "-f",
            "{p} [{f}]",
        ])
        .args(features)
        .output()
        .expect("cargo runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("utf-8")
}

fn way_line(tree: &str) -> &str {
    tree.lines()
        .find(|l| l.starts_with("fs-kernel-os "))
        .expect("the OS crate (link module) is in the tree")
}

#[test]
fn a_release_tree_has_no_fake_caller() {
    let line = way_line(&tree(&[])).to_owned();
    assert!(
        !line.contains("fake"),
        "the release tree has `fake`: {line}"
    );
}

#[test]
fn the_control_the_fake_feature_does_switch_it_on() {
    let tree = tree(&["--features", "fake"]);
    assert!(way_line(&tree).contains("fake"), "{}", way_line(&tree));
}
