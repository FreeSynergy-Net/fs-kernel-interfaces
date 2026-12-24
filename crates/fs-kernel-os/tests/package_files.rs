//! The files of a package: a plain list with an install scope, refused when it is not plain or too long.

use std::path::PathBuf;

use fs_kernel_os::{InstallScope, MAX_FILES, OsRefusalKind, PackageFiles};

fn one(path: &str) -> Vec<PathBuf> {
    vec![PathBuf::from(path)]
}

#[test]
fn a_plain_list_keeps_its_paths_and_its_scope() {
    let files = PackageFiles::new(one("/usr/bin/tool"), InstallScope::ThisUser).expect("plain");
    assert_eq!(files.paths(), one("/usr/bin/tool").as_slice());
    assert_eq!(files.scope(), InstallScope::ThisUser);
}

#[test]
fn the_default_is_empty_and_system_scope() {
    let files = PackageFiles::default();
    assert_eq!(files.paths().len(), 0);
    assert_eq!(files.scope(), InstallScope::System);
}

#[test]
fn a_path_that_is_not_plain_is_refused() {
    for bad in ["relative/tool", "/usr/../etc/passwd", "/usr/./bin/tool"] {
        let refused = PackageFiles::new(one(bad), InstallScope::System).expect_err(bad);
        assert_eq!(refused.kind(), OsRefusalKind::CannotProve, "{bad}");
    }
}

#[test]
fn a_list_over_the_bound_is_refused_not_cut() {
    let many = vec![PathBuf::from("/usr/bin/tool"); MAX_FILES + 1];
    let refused = PackageFiles::new(many, InstallScope::System).expect_err("over the bound");
    assert_eq!(refused.kind(), OsRefusalKind::CannotProve);
    let edge = vec![PathBuf::from("/usr/bin/tool"); MAX_FILES];
    assert!(PackageFiles::new(edge, InstallScope::System).is_ok());
}

#[test]
fn a_backslash_climb_is_refused_too() {
    for bad in [r"/C:\a\..\b", r"/a\.\b"] {
        let refused = PackageFiles::new(one(bad), InstallScope::System).expect_err(bad);
        assert_eq!(refused.kind(), OsRefusalKind::CannotProve, "{bad}");
    }
}
