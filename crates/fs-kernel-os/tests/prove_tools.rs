//! Rows of the proof of a system tool and of the launcher floor (advisor row M3): the closed list, the names, the identity and the declared binary.

#![cfg(any(target_os = "linux", target_os = "android"))] // the tool floor of the kernel (/usr, /bin, /sbin) and the real tools these rows read exist on these systems only; other targets trust nothing, which `tests/prove.rs` covers with the places of the fixture

mod common;

use std::path::Path;

use common::lying::Lying;
use fs_kernel_os::{Anchor, PlaceRefusal, SystemAnchors, trust_system_tool};

#[test]
fn only_a_listed_tool_that_is_no_launcher_is_elevatable() {
    let bin = || Anchor::new("/usr/bin").expect("absolute");
    let family = Lying(SystemAnchors {
        starter: bin(),
        modules: bin(),
        programs: bin(),
        share: bin(),
        tools: vec![bin()],
        // somebody lists the shell, env and python: the name floor still refuses them; `ls` is harmless but NOT listed
        elevatable: vec![
            "/usr/bin/true".into(),
            "/usr/bin/sh".into(),
            "/usr/bin/env".into(),
            "/usr/bin/python3".into(),
        ],
    });
    assert!(
        trust_system_tool(&family, Path::new("/usr/bin/true")).is_ok(),
        "a listed tool passes"
    );
    for launcher in ["/usr/bin/sh", "/usr/bin/env", "/usr/bin/python3"] {
        assert_eq!(
            trust_system_tool(&family, Path::new(launcher)),
            Err(PlaceRefusal::Launcher),
            "{launcher} is never elevated, even listed"
        );
    }
    // a root-owned tool with a harmless name that the family did not list is refused too
    assert_eq!(
        trust_system_tool(&family, Path::new("/usr/bin/ls")),
        Err(PlaceRefusal::NotListed)
    );
    assert_eq!(
        trust_system_tool(&family, Path::new("/usr/bin/harmless-tool")),
        Err(PlaceRefusal::NotListed)
    );
}

#[test]
fn the_name_floor_refuses_a_listed_shell_the_identity_row_is_in_prove_rs() {
    // NOTE (card K7): this test proves only the NAME floor for a listed `sh`. The real IDENTITY row (a file with the device and inode of `sh`
    // is a launcher under any name) is the unit test `a_file_with_the_identity_of_sh_is_a_launcher_under_any_name` in src/prove.rs.
    // Needs a root-owned hard link to sh, which only root can make: the identity rule is proved on the walk's own facts instead.
    // `/usr/bin/sh` and `/bin/sh` are the same file on a usr-merged system: both are refused (name floor), and the identity floor
    // refuses any path that is that file under ANOTHER name (the unit row in prove.rs builds the identity of `sh`).
    let bin = || Anchor::new("/usr/bin").expect("absolute");
    let family = Lying(SystemAnchors {
        starter: bin(),
        modules: bin(),
        programs: bin(),
        share: bin(),
        tools: vec![bin()],
        elevatable: vec!["/usr/bin/sh".into()],
    });
    assert_eq!(
        trust_system_tool(&family, Path::new("/usr/bin/sh")),
        Err(PlaceRefusal::Launcher)
    );
}

#[test]
fn versioned_interpreters_and_debuggers_are_launchers_by_prefix_or_name() {
    let bin = || Anchor::new("/usr/bin").expect("absolute");
    let names = [
        "perl5.36",
        "ruby3.2",
        "lua5.4",
        "nodejs",
        "php8.2",
        "python3.12",
        "tclsh",
        "wish",
        "expect",
        "pwsh",
        "systemd-run",
        "run0",
        "strace",
        "gdb",
    ];
    let family = Lying(SystemAnchors {
        starter: bin(),
        modules: bin(),
        programs: bin(),
        share: bin(),
        tools: vec![bin()],
        elevatable: names
            .iter()
            .map(|n| format!("/usr/bin/{n}").into())
            .collect(),
    });
    for name in names {
        assert_eq!(
            trust_system_tool(&family, Path::new(&format!("/usr/bin/{name}"))),
            Err(PlaceRefusal::Launcher),
            "{name} is a launcher even when listed"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_declared_binary_keeps_the_identity_of_the_proved_file() {
    use std::os::unix::fs::MetadataExt as _;
    let bin = || Anchor::new("/usr/bin").expect("absolute");
    let family = Lying(SystemAnchors {
        starter: bin(),
        modules: bin(),
        programs: bin(),
        share: bin(),
        tools: vec![],
        elevatable: vec![],
    });
    let declared =
        fs_kernel_os::declare_binary(&family, Path::new("/usr/bin/true")).expect("a plain program");
    let meta = std::fs::metadata("/usr/bin/true").expect("true");
    assert!(declared.is_file(meta.dev(), meta.ino()));
    assert!(
        !declared.is_file(meta.dev(), meta.ino() + 1),
        "another file is not the declared binary"
    );
    assert_eq!(declared.path(), Path::new("/usr/bin/true"));
    let program = fs_kernel_os::trust_declared(&declared);
    assert_eq!(program.path(), declared.path());
    assert_eq!(program.identity(), Some(declared.identity()));
    assert_eq!(program.origin(), fs_kernel_os::ProgramOrigin::Ours);
    // the same refusals as for a program: outside the floor
    assert_eq!(
        fs_kernel_os::declare_binary(&family, Path::new("/tmp/evil")).unwrap_err(),
        PlaceRefusal::Outside
    );
}
