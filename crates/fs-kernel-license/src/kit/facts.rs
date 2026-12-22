//! The standard facts the rows ask about.
//!
//! Pattern: Value Object (test data) - words of the ODRL vocabulary and the duties the published texts of six licenses
//! require. Facts fixed by those standards, so they may stand in code; the table under test is what is checked against them.

use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{Prose, Utc};

use crate::{Action, Claim, Duty, License, LicenseName, Provenance, StatedBy, Term};

/// A word of the vocabulary.
pub(super) fn term(word: &str) -> Term {
    Term::parse(word).expect("a word of the vocabulary")
}

/// A left operand of the vocabulary.
pub(super) fn operand(word: &str) -> crate::Operand {
    crate::Operand::parse(word).expect("a left operand")
}

/// The actions the rows ask about.
pub(super) fn actions() -> Vec<Action> {
    ["reproduce", "distribute", "derive", "commercialize"]
        .iter()
        .map(|a| term(&format!("odrl:{a}")))
        .collect()
}

/// Six licenses and the duties their texts attach to distributing (CC0: none; MIT, Apache-2.0, CC-BY-4.0: the notice or
/// attribution; CC-BY-SA-4.0 and ODbL-1.0: that and share-alike).
pub(super) fn duty_facts() -> Vec<(&'static str, Vec<Duty>)> {
    let attribute = Duty::of(term("odrl:attribute"));
    let share = Duty::of(term("odrl:shareAlike"));
    vec![
        ("CC0-1.0", vec![]),
        ("MIT", vec![attribute.clone()]),
        ("Apache-2.0", vec![attribute.clone()]),
        ("CC-BY-4.0", vec![attribute.clone()]),
        ("CC-BY-SA-4.0", vec![attribute.clone(), share.clone()]),
        ("ODbL-1.0", vec![attribute, share]),
    ]
}

/// A claim of nobody in particular: only the license's rows are under test.
pub(super) fn claim() -> Claim {
    Claim::new(
        Provenance::made_by_me(),
        StatedBy::TheSource,
        Utc::from_millis(0),
        Prose::default(),
    )
}

/// The license `text` as the table under test has it.
pub(super) fn named(text: &str, known: &dyn crate::KnownPolicies) -> License {
    License::named(LicenseName::parse(text).expect("a license"), claim(), known)
}
