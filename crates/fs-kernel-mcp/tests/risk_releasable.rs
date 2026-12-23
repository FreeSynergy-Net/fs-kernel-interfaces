//! `RiskClass::releasable` (0.7.2, additive): the floor of what a person can ever release.
//!
//! Pattern: none (tests). Red when a class that asks always, or the excluded class, becomes releasable.

use fs_kernel_mcp::RiskClass;

#[test]
fn only_read_add_and_change_can_be_released() {
    for class in [RiskClass::Read, RiskClass::Add, RiskClass::Change] {
        assert!(class.releasable(), "{class:?}");
    }
    for class in [
        RiskClass::Destructive,
        RiskClass::ActsInName,
        RiskClass::Excluded,
        RiskClass::Unknown,
    ] {
        assert!(!class.releasable(), "{class:?}");
    }
}

#[test]
fn nothing_that_asks_always_is_releasable() {
    for name in [
        "read",
        "add",
        "change",
        "destructive",
        "acts-in-name",
        "excluded",
        "unknown",
    ] {
        let class = RiskClass::parse(name).expect("a class");
        assert!(!(class.asks_always() && class.releasable()), "{name}");
    }
}
