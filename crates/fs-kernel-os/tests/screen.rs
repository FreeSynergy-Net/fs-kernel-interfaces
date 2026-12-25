//! K20 and the screen part of a family.

use std::sync::Arc;

use fs_kernel_types::contract_name::CheckedName;

use fs_kernel_os::kit::{FakeFamily, FakeScreen, Stand, check_root, check_screen};
use fs_kernel_os::{
    FamilyName, OsFamily, OsRefusal, ScreenId, ScreenInfo, ScreenSource, WindowId, WindowInfo,
};

fn screen(id: u64, primary: bool) -> ScreenInfo {
    ScreenInfo {
        id: ScreenId::new(id),
        name: format!("screen-{id}"),
        width: 1920,
        height: 1080,
        scale: 1.0,
        primary,
    }
}

fn window(id: u64, minimized: bool) -> WindowInfo {
    WindowInfo {
        id: WindowId::new(id),
        title: String::new(),
        app_name: "program".to_owned(),
        width: 800,
        height: 600,
        minimized,
    }
}

fn blind() -> FakeScreen {
    FakeScreen::blind(OsRefusal::unsupported("os.screen", "no display"))
}

#[test]
fn k20_a_source_lists_and_a_blind_one_refuses() {
    let listing = FakeScreen::listing(
        vec![screen(1, true), screen(2, false)],
        vec![window(10, false), window(11, true)],
    );
    assert_eq!(check_screen(&listing, 2, 2, &blind()), Vec::<&str>::new());
    let windows = listing.windows().expect("listed");
    assert!(windows.iter().any(|w| w.minimized));
}

#[test]
fn k20_is_red_for_the_broken_sources() {
    let two_primary = FakeScreen::listing(vec![screen(1, true), screen(2, true)], vec![]);
    assert_eq!(
        check_screen(&two_primary, 2, 0, &blind()),
        ["K20 exactly one screen is primary"]
    );
    let same_id = FakeScreen::listing(
        vec![screen(1, true)],
        vec![window(5, false), window(5, false)],
    );
    assert_eq!(
        check_screen(&same_id, 1, 2, &blind()),
        ["K20 a window id is listed once"]
    );
    // a source that answers an empty list where it cannot ask is the lie the row exists for
    let lying = FakeScreen::listing(vec![], vec![]);
    assert_eq!(
        check_screen(
            &FakeScreen::listing(vec![screen(1, true)], vec![]),
            1,
            0,
            &lying
        ),
        ["K20 a source that cannot be asked refuses and never answers with an empty list"]
    );
}

#[test]
fn the_root_answers_the_screen_away_and_a_family_may_bring_it() {
    let root = FakeFamily::root(FamilyName::parse("os").expect("name"));
    assert_eq!(check_root(&root), Vec::<&str>::new());
    assert!(root.screen().away().is_some());

    let root: Arc<dyn OsFamily> = Arc::new(root);
    let mut child = FakeFamily::new(FamilyName::parse("unix").expect("name"), vec![root], |_| {
        fs_kernel_os::Fit::No
    });
    child.screen = Stand::Own(Arc::new(FakeScreen::listing(vec![screen(1, true)], vec![])));
    assert!(child.screen().away().is_none());
}
