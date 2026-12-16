//! The matcher of the refused vault words against its kit, its list and three mutants.
//! Pattern: Strategy (a flawed matcher replaces the standard one). Red when a mutant passes.
#![cfg(feature = "conformance")]

use fs_kernel_interfaces::vault::conformance::run_word_matcher_conformance;
use fs_kernel_interfaces::vault::{
    VAULT_REFUSED_WORDS, VaultAction, VaultWord, VaultWords, WordMatcher,
};

#[test]
fn the_standard_matcher_passes_every_row() {
    let report = run_word_matcher_conformance(&VaultWords::standard());
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 55,
        "only {} checks ran",
        report.checked()
    );
}

#[test]
fn the_list_holds_the_three_words_and_actions_use_the_same_wire_words() {
    let all: Vec<&str> = VaultWords::standard()
        .all()
        .iter()
        .map(VaultWord::as_str)
        .collect();
    assert_eq!(all, ["introduce", "lease", "show-once"]);
    assert!(VAULT_REFUSED_WORDS.contains("show-once"));
    assert_eq!(VaultAction::Lease.word().as_str(), "lease");
    assert_eq!(VaultAction::ShowOnce.word().as_str(), "show-once");
    let mut seen = std::collections::HashSet::new();
    for a in VaultAction::ALL {
        assert!(seen.insert(a.word()), "{a:?} shares its word");
    }
}

/// Compares the plain string: no folding at all.
struct PlainStrings(VaultWords);
impl WordMatcher for PlainStrings {
    fn refused_part(&self, written: &str) -> Option<VaultWord> {
        self.0.all().into_iter().find(|w| w.as_str() == written)
    }
}

/// Matches a word that merely CONTAINS a listed one.
struct Substrings(VaultWords);
impl WordMatcher for Substrings {
    fn refused_part(&self, written: &str) -> Option<VaultWord> {
        let low = written.to_lowercase().replace('_', "-");
        self.0.all().into_iter().find(|w| low.contains(w.as_str()))
    }
}

/// Folds case, `-` and `_` and the prefix, but not camelCase.
struct NoCamel(VaultWords);
impl WordMatcher for NoCamel {
    fn refused_part(&self, written: &str) -> Option<VaultWord> {
        let low = written.to_lowercase().replace('_', "-");
        let bare = low.as_str();
        self.0.all().into_iter().find(|w| w.as_str() == bare)
    }
}

#[test]
fn every_flawed_matcher_turns_a_row_red() {
    let std = VaultWords::standard;
    let cases: [(&str, &dyn WordMatcher, &str); 3] = [
        ("plain strings", &PlainStrings(std()), "W"),
        ("substrings", &Substrings(std()), "W3"),
        ("no camelCase", &NoCamel(std()), "W2"),
    ];
    for (name, matcher, prefix) in cases {
        let report = run_word_matcher_conformance(matcher);
        assert!(
            report
                .failures()
                .iter()
                .any(|f| f.rule().as_str().starts_with(prefix)),
            "the {name} matcher was not caught by {prefix}"
        );
    }
}

/// Keeps the hyphens of the candidate, so `show-once` never meets the hyphenless key of the list.
struct KeepsHyphens(VaultWords);
impl WordMatcher for KeepsHyphens {
    fn refused_part(&self, written: &str) -> Option<VaultWord> {
        let low = written.to_lowercase().replace('_', "");
        self.0
            .all()
            .into_iter()
            .find(|w| w.as_str().replace('-', "") == low)
    }
}

#[test]
fn a_matcher_that_keeps_hyphens_is_caught() {
    let report = run_word_matcher_conformance(&KeepsHyphens(VaultWords::standard()));
    assert!(
        report
            .failures()
            .iter()
            .any(|f| f.rule().as_str().starts_with("W2")),
        "not caught: {:#?}",
        report.failures()
    );
}

/// Asks only the last dot part.
struct LastPartOnly(VaultWords);
impl WordMatcher for LastPartOnly {
    fn refused_part(&self, part: &str) -> Option<VaultWord> {
        self.0.refused_part(part)
    }
    fn refuses(&self, written: &str) -> Option<VaultWord> {
        self.refused_part(written.rsplit('.').next().unwrap_or(""))
    }
}

#[test]
fn a_refuses_that_checks_only_the_last_part_is_caught() {
    let report = run_word_matcher_conformance(&LastPartOnly(VaultWords::standard()));
    assert!(
        report
            .failures()
            .iter()
            .any(|f| f.rule().as_str().starts_with("W1")),
        "not caught: {:#?}",
        report.failures()
    );
}

/// The old `key`: drops only `-` and `_`, so padding and invisible marks hide the word.
struct OldKey(VaultWords);
impl WordMatcher for OldKey {
    fn refused_part(&self, part: &str) -> Option<VaultWord> {
        let old: String = part
            .chars()
            .filter(|c| *c != '-' && *c != '_')
            .flat_map(char::to_lowercase)
            .collect();
        self.0
            .all()
            .into_iter()
            .find(|w| w.as_str().replace('-', "") == old)
    }
}

#[test]
fn a_matcher_with_the_old_key_is_caught_by_w5() {
    let report = run_word_matcher_conformance(&OldKey(VaultWords::standard()));
    assert!(
        report
            .failures()
            .iter()
            .any(|f| f.rule().as_str().starts_with("W5")),
        "not caught: {:#?}",
        report.failures()
    );
}
