//! `RiskClass::of_mark`: no mark is `Unknown`, and stays distinct from a mark that says `Unknown`. Pattern: none (tests).

use fs_kernel_mcp::{Mark, RiskClass};

fn mark(class: RiskClass) -> Mark {
    Mark {
        class,
        capability: None,
        resource: false,
        reason: None,
    }
}

#[test]
fn no_mark_is_unknown_and_never_read() {
    assert_eq!(RiskClass::of_mark(None), RiskClass::Unknown);
    assert!(RiskClass::of_mark(None).asks_always());
}

#[test]
fn a_mark_keeps_its_class_and_an_unknown_mark_is_still_a_mark() {
    for class in [RiskClass::Read, RiskClass::Excluded, RiskClass::Unknown] {
        assert_eq!(RiskClass::of_mark(Some(&mark(class))), class);
    }
    assert_ne!(None::<Mark>, Some(mark(RiskClass::Unknown)));
}
