//! Reference by name (RN-1): the value `Named`.
//!
//! Pattern: none (test).

use fs_kernel_interfaces::module::Named;

fn parts(named: &Named) -> (&str, Option<&str>, bool) {
    match named {
        Named::Shown {
            name,
            detail,
            asker,
            ..
        } => (name, detail.as_deref(), *asker),
        _ => panic!("not shown: {named:?}"),
    }
}

#[test]
fn each_builder_sets_exactly_its_part() {
    let plain = Named::shown("Ada");
    assert_eq!(parts(&plain), ("Ada", None, false));
    let detail = plain.clone().with_detail("London");
    assert_eq!(parts(&detail), ("Ada", Some("London"), false));
    assert_eq!(parts(&plain.of_asker()), ("Ada", None, true));
    assert_eq!(parts(&detail.of_asker()), ("Ada", Some("London"), true));
}

#[test]
fn gone_and_not_shown_never_get_text_or_the_asker_mark() {
    for silent in [Named::Gone, Named::NotShown] {
        assert_eq!(silent.clone().with_detail("London"), silent);
        assert_eq!(silent.clone().of_asker(), silent);
    }
}
