//! The arguments of an elevated run are typed: a compiled-in word, a package name, or a file of the private place; never a
//! string (the `compile_fail` rows sit on `Argument`). And a program whose file was never read has no place in an elevated run.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use fs_kernel_os::kit::FakePlaces;
use fs_kernel_os::{Anchor, Argument, ElevatedRun, OsRefusalKind, PackageName, PrivatePath};

fn place() -> (tempfile::TempDir, Anchor) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let real = fs::canonicalize(dir.path()).expect("the real path");
    let anchor = Anchor::new(real).expect("absolute");
    (dir, anchor)
}

fn refused(place: &Anchor, path: &Path) -> bool {
    PrivatePath::new(place, path).is_err_and(|e| e.kind() == OsRefusalKind::Forbidden)
}

#[test]
fn a_file_inside_the_place_is_a_private_path() {
    let (_dir, place) = place();
    let file = place.path().join("one.deb");
    fs::write(&file, b"x").unwrap();
    let private = PrivatePath::new(&place, &file).expect("inside");
    assert_eq!(private.path(), file);
}

#[test]
fn a_file_outside_the_place_is_refused() {
    let (_dir, place) = place();
    let (_other_dir, other) = self::place();
    let file = other.path().join("two.deb");
    fs::write(&file, b"x").unwrap();
    assert!(refused(&place, &file));
}

#[test]
fn the_place_itself_a_folder_and_a_missing_file_are_refused() {
    let (_dir, place) = place();
    assert!(refused(&place, place.path()));
    let folder = place.path().join("sub");
    fs::create_dir(&folder).unwrap();
    assert!(refused(&place, &folder));
    assert!(refused(&place, &place.path().join("missing.deb")));
}

#[test]
fn a_climbing_or_dotted_path_is_refused_even_when_it_lands_inside() {
    let (_dir, place) = place();
    let file = place.path().join("one.deb");
    fs::write(&file, b"x").unwrap();
    assert!(refused(&place, &place.path().join("sub/../one.deb")));
    assert!(refused(&place, &place.path().join("./one.deb")));
    assert!(refused(&place, Path::new("one.deb")));
}

#[test]
fn a_link_as_the_file_or_on_the_way_is_refused() {
    let (_dir, place) = place();
    let (_other_dir, other) = self::place();
    let target = other.path().join("secret");
    fs::write(&target, b"x").unwrap();
    let link = place.path().join("link.deb");
    symlink(&target, &link).unwrap();
    assert!(refused(&place, &link));
    let folder_link = place.path().join("folder");
    symlink(other.path(), &folder_link).unwrap();
    assert!(refused(&place, &folder_link.join("secret")));
}

#[test]
fn arguments_are_rendered_as_the_program_receives_them() {
    let (_dir, place) = place();
    let file = place.path().join("one.deb");
    fs::write(&file, b"x").unwrap();
    let tool = FakePlaces::standard()
        .mint_tool(&FakePlaces::tool_path("good"))
        .unwrap();
    let run = ElevatedRun::made_up_for_kit(
        tool,
        vec![
            Argument::Flag("install"),
            Argument::EndOfOptions,
            Argument::Package(PackageName::new("fs-demo").unwrap()),
            Argument::File(PrivatePath::new(&place, &file).unwrap()),
        ],
    )
    .unwrap();
    let rendered: Vec<_> = run
        .arguments()
        .iter()
        .map(|a| a.to_string_lossy())
        .collect();
    assert_eq!(rendered[0], "install");
    assert_eq!(rendered[2], "fs-demo");
    assert_eq!(rendered[3], file.to_string_lossy());
    assert_eq!(run.typed_arguments().len(), 4);
}

#[test]
fn a_package_name_cannot_open_an_option() {
    assert!(PackageName::new("--root=/x").is_none());
    assert!(PackageName::new("-y").is_none());
    assert!(PackageName::new("a b").is_none());
}

#[test]
fn a_program_without_the_identity_of_a_checked_file_is_never_elevated() {
    // the fake places mint a system tool WITHOUT an identity (no real file was read): the real constructor refuses it
    let tool = FakePlaces::standard()
        .mint_tool(&FakePlaces::tool_path("good"))
        .unwrap();
    assert!(tool.identity().is_none());
    let refused = ElevatedRun::new(tool, Vec::new()).unwrap_err();
    assert_eq!(refused.kind(), OsRefusalKind::Forbidden);
}

fn tool() -> fs_kernel_os::TrustedProgram {
    FakePlaces::standard()
        .mint_tool(&FakePlaces::tool_path("good"))
        .unwrap()
}

fn run_of(arguments: Vec<Argument>) -> Result<ElevatedRun, fs_kernel_os::OsRefusal> {
    ElevatedRun::made_up_for_kit(tool(), arguments)
}

fn plain_file(place: &Anchor) -> PrivatePath {
    let file = place.path().join("one.deb");
    fs::write(&file, b"x").unwrap();
    PrivatePath::new(place, &file).unwrap()
}

fn package() -> Argument {
    Argument::Package(PackageName::new("fs-demo").unwrap())
}

#[test]
fn the_marker_renders_two_dashes() {
    assert_eq!(Argument::EndOfOptions.rendered(), "--");
}

#[test]
fn one_marker_before_the_positionals_passes_and_renders_exactly() {
    let (_dir, place) = place();
    let file = plain_file(&place);
    let path = file.path().as_os_str().to_owned();
    let run = run_of(vec![
        Argument::Flag("install"),
        Argument::EndOfOptions,
        package(),
        Argument::File(file),
    ])
    .unwrap();
    let expected: Vec<std::ffi::OsString> =
        vec!["install".into(), "--".into(), "fs-demo".into(), path];
    assert_eq!(run.arguments(), expected.as_slice());
}

#[test]
fn a_second_marker_is_refused() {
    let refusal = run_of(vec![Argument::EndOfOptions, Argument::EndOfOptions]).unwrap_err();
    assert_eq!(refusal.kind(), OsRefusalKind::Forbidden);
    let refusal = run_of(vec![
        Argument::EndOfOptions,
        Argument::Flag("-y"),
        Argument::EndOfOptions,
    ])
    .unwrap_err();
    assert_eq!(refusal.kind(), OsRefusalKind::Forbidden);
}

#[test]
fn a_package_or_file_before_the_marker_is_refused() {
    let (_dir, place) = place();
    let refusal = run_of(vec![package(), Argument::EndOfOptions]).unwrap_err();
    assert_eq!(refusal.kind(), OsRefusalKind::Forbidden);
    let refusal = run_of(vec![
        Argument::File(plain_file(&place)),
        Argument::EndOfOptions,
    ])
    .unwrap_err();
    assert_eq!(refusal.kind(), OsRefusalKind::Forbidden);
}

#[test]
fn a_marker_as_the_last_argument_passes() {
    let run = run_of(vec![Argument::Flag("install"), Argument::EndOfOptions]).unwrap();
    assert_eq!(run.arguments(), ["install", "--"]);
}

#[test]
fn the_word_dash_dash_as_a_flag_is_refused() {
    let refusal = run_of(vec![Argument::Flag("--")]).unwrap_err();
    assert_eq!(refusal.kind(), OsRefusalKind::Forbidden);
}

#[test]
fn a_run_without_the_marker_renders_as_before() {
    let run = run_of(vec![
        Argument::Flag("install"),
        Argument::Flag("-y"),
        package(),
    ])
    .unwrap();
    assert_eq!(run.arguments(), ["install", "-y", "fs-demo"]);
}
