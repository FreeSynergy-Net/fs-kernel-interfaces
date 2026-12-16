//! Rows W1 to W5 (asked through `refuses`, the one call of forms V8): a matcher of the refused vault words (forms V8).
//!
//! Pattern: Template Method (a fixed list of rows over one [`WordMatcher`]). Every refusal row is negative: a near word that matches is red.

use fs_kernel_fixture_kit::Report;

use crate::vault::{VaultAction, VaultWord, WordMatcher};

fn wire(matcher: &dyn WordMatcher, written: &str) -> Option<VaultWord> {
    matcher.refuses(written)
}

/// Run every row against `matcher`.
pub fn run_word_matcher_conformance(matcher: &dyn WordMatcher) -> Report {
    let mut r = Report::default();
    row_w1_lease(matcher, &mut r);
    row_w2_show_once(matcher, &mut r);
    row_w2_introduce(matcher, &mut r);
    row_w3_near_words(matcher, &mut r);
    row_w5_lease_padding(matcher, &mut r);
    row_w5_show_once_padding(matcher, &mut r);
    row_w4_wire_word(matcher, &mut r);
    r
}

fn row_w1_lease(matcher: &dyn WordMatcher, r: &mut Report) {
    let lease = VaultAction::Lease.word();
    for written in [
        "lease",
        "Lease",
        "LEASE",
        "vault.lease",
        "Vault.Lease",
        "a.lease",
        "vault.vault.lease",
        ".lease",
        "lease.",
        "a..lease",
        "other.lease",
        "lease.vault",
        "-lease",
        "lease-",
        "le_ase",
    ] {
        r.ensure(
            wire(matcher, written) == Some(lease),
            "W1 a spelling of lease matches",
        );
    }
}

fn row_w2_show_once(matcher: &dyn WordMatcher, r: &mut Report) {
    let show_once = VaultAction::ShowOnce.word();
    for written in [
        "showOnce",
        "ShowOnce",
        "show-once",
        "show_once",
        "Show_Once",
        "SHOW-ONCE",
        "SHOW_ONCE",
        "SHOWONCE",
        "showonce",
        "Showonce",
        "vault.SHOWONCE",
        "vault.show-once",
        "vault.showOnce",
        "x.showOnce.y",
        "x.show_once.y",
    ] {
        r.ensure(
            wire(matcher, written) == Some(show_once),
            "W2 a spelling of show-once matches (camelCase, - and _ folded)",
        );
    }
}

fn row_w2_introduce(matcher: &dyn WordMatcher, r: &mut Report) {
    for written in ["Introduce", "introduce", "vault.introduce", "INTRODUCE"] {
        r.ensure(
            wire(matcher, written).is_some_and(|w| w.as_str() == "introduce"),
            "W2 a spelling of introduce matches",
        );
    }
}

fn row_w3_near_words(matcher: &dyn WordMatcher, r: &mut Report) {
    for written in [
        "lease-time",
        "leasing",
        "leased",
        "introduction",
        "introduces",
        "show",
        "once",
        "show-once-more",
        "show-onceler",
        "showonceler",
        "",
        " ",
        ".",
        "vault",
        "vault.",
        "a.leasing",
        "vault.leasing",
        "x.lease-time.y",
        "..",
        "input",
    ] {
        r.ensure(
            wire(matcher, written).is_none(),
            "W3 a near word or a word of another path matches nothing",
        );
    }
}

fn row_w5_lease_padding(matcher: &dyn WordMatcher, r: &mut Report) {
    let lease = VaultAction::Lease.word();
    for written in [
        " lease",
        "lease ",
        "LEASE\n",
        "lease\u{200b}",
        "vault:lease",
        "vault/lease",
        "a:b/lease",
    ] {
        r.ensure(
            wire(matcher, written) == Some(lease),
            "W5 padding, invisible marks and : / separators never hide lease",
        );
    }
}

fn row_w5_show_once_padding(matcher: &dyn WordMatcher, r: &mut Report) {
    let show_once = VaultAction::ShowOnce.word();
    for written in [
        "show once",
        "Show Once",
        " show once ",
        "SHOW  ONCE",
        "show\u{200b}once",
    ] {
        r.ensure(
            wire(matcher, written) == Some(show_once),
            "W5 padding, invisible marks and spaces never hide show-once",
        );
    }
}

fn row_w4_wire_word(matcher: &dyn WordMatcher, r: &mut Report) {
    r.ensure(
        wire(matcher, "lease").map(|w| w.as_str()) == Some("lease"),
        "W4 the answer carries the wire word",
    );
}
