//! The rows every source of offers runs.
//!
//! Pattern: Conformance suite (Template Method) - a fixed list of rows against the answer of the source under test. Test
//! equipment, behind the cargo feature `conformance`; it follows the ROWS, not semver.

use std::collections::BTreeSet;

use super::{Offers, OffersScope, OffersSource};

/// The broken rows of one answer; empty means conformant. Rows: OF1 a word is never both offered and locked; OF2 every word
/// appears once; OF3 every locked word carries a reason (a name, by its type) and every
/// offered word a workflow (the pair is read back); OF7 what a locked word waits for lists each `Needed` once; OF4 is retired (it compared a value with itself; the order is held by OF6, whose equality includes it).
#[must_use]
pub fn check_offers_value(offers: &Offers) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let offered: Vec<_> = offers.offered().map(|o| o.word().clone()).collect();
    let locked: Vec<_> = offers.locked().map(|l| l.word().clone()).collect();
    if offered.iter().any(|word| locked.contains(word)) {
        broken.push("OF1 a word is never both offered and locked");
    }
    let all: BTreeSet<_> = offered.iter().chain(locked.iter()).collect();
    if all.len() != offered.len() + locked.len() {
        broken.push("OF2 every word appears once");
    }
    if offers
        .offered()
        .any(|o| offers.workflow_of(o.word()) != Some(o.workflow()))
        || offers
            .locked()
            .any(|l| offers.reason_of(l.word()) != Some(l.reason()))
    {
        broken.push("OF3 an offered word has its workflow and a locked word its reason");
    }
    if offers
        .locked()
        .any(|l| l.missing().iter().collect::<BTreeSet<_>>().len() != l.missing().len())
    {
        broken.push("OF7 a locked word lists each thing it waits for once");
    }
    broken
}

/// The broken rows of a source for `scope`, and for `absent`: words the source's kind does not carry (they must not appear,
/// offered or locked: OF5). Same answer twice (OF6: resolved once, the same every time, in the same order). An offer is never a permission: `Offers` holds no right and `OffersSource` has no way to grant one (the door decides again at invoke); the kit has no door, so this is the documented property tested in `tests/object_offers.rs`.
pub async fn check_offers(
    source: &dyn OffersSource,
    scope: &OffersScope,
    absent: &[fs_kernel_types::contract_name::CommandWord],
) -> Vec<&'static str> {
    let first = source.offers(scope).await;
    let second = source.offers(scope).await;
    let (Ok(first), Ok(second)) = (first, second) else {
        return vec!["OF0 asking for offers is answered, not refused"];
    };
    let mut broken = check_offers_value(&first);
    let shown = |word: &fs_kernel_types::contract_name::CommandWord| {
        first.offered().any(|o| o.word() == word) || first.locked().any(|l| l.word() == word)
    };
    if absent.iter().any(shown) {
        broken.push("OF5 an absent word is never offered nor shown locked");
    }
    if first != second {
        broken.push("OF6 the same ask gives the same answer");
    }
    broken
}

/// OF8: no existence oracle. The answer for a record the asker may not see (`hidden`) equals the answer for a kind that does
/// not exist (`unknown`); the two answers are compared, so a source that shows anything for the hidden record is caught.
pub async fn check_offers_hidden(
    source: &dyn OffersSource,
    hidden: &OffersScope,
    unknown: &OffersScope,
) -> Vec<&'static str> {
    let (Ok(seen), Ok(none)) = (source.offers(hidden).await, source.offers(unknown).await) else {
        return vec!["OF0 asking for offers is answered, not refused"];
    };
    if seen == none {
        Vec::new()
    } else {
        vec!["OF8 a hidden record answers exactly like an unknown kind"]
    }
}
