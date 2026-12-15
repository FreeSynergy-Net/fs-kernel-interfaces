//! The theme contract: the moved objects behave as they did, the kit passes the reference registry and names each mutant.

use fs_kernel_catalogs::conformance::run_themes;
use fs_kernel_catalogs::themes::{
    Layered, MemoryRegistry, Origin, StyleName, ThemeError, ThemeFile, ThemeKind, ThemeRef,
    ThemeRegistry, is_valid_name,
};

fn name(text: &str) -> StyleName {
    StyleName::parse(text).expect("a name")
}

fn memory() -> MemoryRegistry {
    MemoryRegistry::new(Origin::System)
        .with(ThemeKind::Style, &name("soft"), "a")
        .with(ThemeKind::Style, &name("soft.light"), "l")
        .with(ThemeKind::Style, &name("paper"), "p")
}

#[test]
fn the_rule_of_a_name_is_one() {
    for bad in ["", ".hidden", "a/b", "a\\b", "a,b", "a@user", "a b"] {
        assert!(!is_valid_name(bad), "{bad:?}");
        assert!(StyleName::parse(bad).is_err(), "{bad:?}");
    }
    assert!(is_valid_name("soft.light"));
}

#[test]
fn a_ref_reads_its_origin() {
    let r = ThemeRef::parse("soft@user").expect("a ref");
    assert_eq!((r.name.as_str(), r.origin), ("soft", Some(Origin::User)));
    assert_eq!(r.to_string(), "soft@user");
    assert_eq!(ThemeRef::parse("soft").expect("a ref").origin, None);
    assert!(ThemeRef::parse("a@b").is_err());
}

#[test]
fn memory_lists_without_parts_and_loads_parts() {
    let m = memory();
    assert_eq!(m.names(ThemeKind::Style), [name("paper"), name("soft")]);
    assert!(m.load(ThemeKind::Style, &name("soft.light")).is_ok());
    assert!(matches!(
        m.load(ThemeKind::Font, &name("soft")),
        Err(ThemeError::NotFound(_))
    ));
}

#[test]
fn layers_never_replace_in_silence() {
    let user = MemoryRegistry::new(Origin::User).with(ThemeKind::Style, &name("soft"), "mine");
    let both = Layered {
        system: memory(),
        user,
    };
    assert_eq!(both.entries(ThemeKind::Style).len(), 3);
    assert_eq!(
        both.load(ThemeKind::Style, &name("soft"))
            .expect("loads")
            .text,
        "a"
    );
    let mine = ThemeRef::parse("soft@user").expect("a ref");
    assert_eq!(
        both.load_from(ThemeKind::Style, &mine).expect("loads").text,
        "mine"
    );
    assert!(ThemeKind::from_word("icon-set").is_some());
}

#[test]
fn the_reference_registry_passes_the_kit() {
    let report = run_themes(&memory(), ThemeKind::Style, &name("missing"));
    assert!(report.is_complete(), "{report:?}");
}

/// A registry with one flaw.
#[derive(Clone, Copy)]
enum Flaw {
    ListsParts,
    ListsUnloadable,
    InventsUnknown,
}

struct Flawed(Flaw);

impl ThemeRegistry for Flawed {
    fn names(&self, _: ThemeKind) -> Vec<StyleName> {
        match self.0 {
            Flaw::ListsParts => vec![name("soft"), name("soft.light")],
            _ => vec![name("soft")],
        }
    }

    fn load(&self, _: ThemeKind, asked: &StyleName) -> Result<ThemeFile, ThemeError> {
        let ok = ThemeFile {
            name: asked.clone(),
            origin: Origin::System,
            text: String::new(),
        };
        match self.0 {
            Flaw::ListsUnloadable => Err(ThemeError::NotFound(ThemeRef::any(asked.clone()))),
            Flaw::ListsParts | Flaw::InventsUnknown => Ok(ok),
        }
    }
}

#[test]
fn each_mutant_is_named() {
    let run = |flaw| run_themes(&Flawed(flaw), ThemeKind::Style, &name("missing"));
    assert!(run(Flaw::ListsParts).failed("themes.names-are-valid"));
    assert!(run(Flaw::ListsUnloadable).failed("themes.load-of-listed-name"));
    assert!(run(Flaw::InventsUnknown).failed("themes.unknown-name-refused"));
    assert!(!run(Flaw::InventsUnknown).failed("themes.names-are-valid"));
}
