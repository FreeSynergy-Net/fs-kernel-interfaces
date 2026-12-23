//! `Requirement` and the order rules (`conformance::run_order`), against a small order over strict versions.

use std::cmp::Ordering;

use fs_kernel_catalogs::Line;
use fs_kernel_catalogs::conformance::run_order;
use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::software::{Compare, Offer, Release, Requirement, VersionOrder};
use fs_kernel_os::PackageName;

/// Orders strict versions; says honestly that it cannot place anything else.
struct Strict;

impl Keyed for Strict {
    fn key(&self) -> &'static str {
        "test-strict"
    }
}

impl VersionOrder for Strict {
    fn compare(&self, a: &Release, b: &Release) -> Ordering {
        self.place(a, b)
            .unwrap_or_else(|| a.as_str().cmp(b.as_str()))
    }

    fn place(&self, a: &Release, b: &Release) -> Option<Ordering> {
        Some(a.strict()?.cmp(&b.strict()?))
    }
}

/// The same texts, but with the default `place`: it believes `compare`.
struct Believing;

impl Keyed for Believing {
    fn key(&self) -> &'static str {
        "test-believing"
    }
}

impl VersionOrder for Believing {
    fn compare(&self, a: &Release, b: &Release) -> Ordering {
        Strict.compare(a, b)
    }
}

fn release(text: &str) -> Release {
    Release::new(text).expect("a release text")
}

fn name() -> PackageName {
    PackageName::new("fs-module-person").expect("a plain name")
}

#[test]
fn the_order_rules_hold_for_an_order_that_can_place_and_for_the_default_place() {
    // `Believing` is handed no unreadable text here: the next test shows what happens when it is.
    for order in [&Strict as &dyn VersionOrder, &Believing] {
        let report = run_order(order, &name(), &release("1.2.0"), &release("1.10.0"), &[]);
        assert!(report.failures().is_empty(), "{:?}", report.failures());
        assert_eq!(report.checked(), 4 + 6 * 6 + 1);
    }
    let odd = [release("26.11_6"), release("nightly")];
    let report = run_order(
        &Strict,
        &name(),
        &release("1.2.0"),
        &release("1.10.0"),
        &odd,
    );
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    assert_eq!(report.checked(), 4 + 6 * 6 + 1 + 2 * 7);
}

/// The counter-proof: an order whose `compare` falls back for a text it cannot read and that did NOT override `place`
/// is fail open - the rules turn red on it.
#[test]
fn an_order_that_falls_back_and_forgot_to_override_place_turns_the_rules_red() {
    let odd = [release("26.11_6")];
    let report = run_order(
        &Believing,
        &name(),
        &release("1.2.0"),
        &release("1.10.0"),
        &odd,
    );
    assert!(
        report
            .failures()
            .iter()
            .any(|f| f.contains("cannot place it")),
        "{:#?}",
        report.failures()
    );
    assert!(
        report
            .failures()
            .iter()
            .any(|f| f.contains("is not fulfilled")),
        "{:#?}",
        report.failures()
    );
}

#[test]
fn a_release_the_order_cannot_place_fulfils_nothing_not_even_ne() {
    let odd = release("26.11_6");
    for compare in [
        Compare::Eq,
        Compare::Ne,
        Compare::Lt,
        Compare::Gt,
        Compare::Le,
        Compare::Ge,
    ] {
        let wanted = Requirement::of(name(), compare, release("1.0.0"));
        assert!(!wanted.met_by(&odd, &Strict), "{}", compare.as_str());
    }
    assert!(
        Requirement::any(name()).met_by(&odd, &Strict),
        "any release is any release"
    );
}

#[test]
fn the_words_of_the_standard_and_nothing_else() {
    assert_eq!(Compare::DEFAULT, Compare::Ge);
    assert_eq!(Compare::parse("ge"), Some(Compare::Ge));
    for word in ["", "GE", ">=", "ge ", "newer"] {
        assert_eq!(Compare::parse(word), None, "{word:?}");
    }
}

#[test]
fn a_new_offer_requires_nothing_and_carries_what_the_reader_puts_in() {
    let mut offer = Offer::new(name(), Line::default());
    assert_eq!(offer.requires, Vec::new());
    offer
        .requires
        .push(Requirement::of(name(), Compare::Ge, release("0.3.0")));
    assert_eq!(
        offer.requires[0].release,
        Some((Compare::Ge, release("0.3.0")))
    );
}
