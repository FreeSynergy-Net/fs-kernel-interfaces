//! The kit row of a condition leaf: a maker refuses what it does not take, it never ignores it.
//!
//! Pattern: Specification (one check, run by every module's own test over its makers) - a description with an argument or a
//! part the maker does not know must not build an object: an ignored argument is a condition that says less than the person
//! who wrote it meant (`answer.equals` with a misspelt `valeu` would hold for everybody).
//!
//! Behind the cargo feature `conformance`. It follows the ROWS, not semver: a new row is meant to break every fixture.

use fs_interfaces::module::Value;
use fs_interfaces::object::{ConditionMaker, ConditionSpec, Registry};

/// What a leaf maker did wrong; empty = green. `good` is a stored description the maker takes (its own kind, no `about.`
/// argument); the maker gets it asked about nothing (`about(&[])`).
#[must_use]
pub fn check_leaf_maker(
    maker: &dyn ConditionMaker,
    good: &ConditionSpec,
    makers: &Registry<dyn ConditionMaker>,
) -> Vec<String> {
    let takes = |spec: &ConditionSpec| {
        spec.about(&[])
            .is_ok_and(|bound| maker.make(&bound, makers).is_ok())
    };
    let mut faults = Vec::new();
    if !takes(good) {
        faults.push("setup: the maker refuses the good description".to_owned());
        return faults;
    }
    let mut unknown = good.clone();
    unknown
        .args
        .push(Value::new("fs-kit-argument-nobody-takes", "1"));
    if takes(&unknown) {
        faults.push("an argument the leaf does not take was ignored, not refused".to_owned());
    }
    let mut with_part = good.clone();
    with_part.parts.push(good.clone());
    if takes(&with_part) {
        faults.push("a part under a leaf was ignored, not refused".to_owned());
    }
    if let Some(first) = good.args.first() {
        let mut twice = good.clone();
        twice.args.push(first.clone());
        if takes(&twice) {
            faults.push("an argument given twice was taken, not refused".to_owned());
        }
    }
    faults
}
