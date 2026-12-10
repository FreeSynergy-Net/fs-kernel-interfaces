//! Tests of the consumer role `PersonLookup` over the fake directory.
//!
//! Pattern: Contract test (the bridge from `PersonDirectory`, the decision over several matches).

use fs_person_directory::{
    AddressMatch, ContactAddress, FakeDirectory, PersonArt, PersonDirectory, PersonLookup,
    ProposeEntry, sample, sample_ref,
};

fn addr(text: &str) -> ContactAddress {
    ContactAddress::parse(text).expect("an address")
}

fn entry(hint: &str, address: &str) -> ProposeEntry {
    ProposeEntry {
        display_hint: hint.to_owned(),
        address: Some(addr(address)),
        origin: None,
    }
}

#[tokio::test]
async fn none_is_not_known() {
    let d = FakeDirectory::new();
    let got = PersonLookup::find_by_address(&d, &addr("mailto:nobody@example.org")).await;
    assert_eq!(got.expect("answer"), AddressMatch::NotKnown);
}

#[tokio::test]
async fn one_is_found() {
    let d = sample();
    let got = PersonLookup::find_by_address(&d, &addr("mailto:assistent.sol@example.org")).await;
    assert_eq!(
        got.expect("answer"),
        AddressMatch::Found(sample_ref(4).expect("ref"))
    );
}

#[tokio::test]
async fn two_are_ambiguous_and_the_first_is_not_returned() {
    // Entries 1, 2 and 3 of the sample share one address.
    let d = sample();
    let got = PersonLookup::find_by_address(&d, &addr("mailto:amara@example.org")).await;
    let got = got.expect("answer");
    assert_eq!(got, AddressMatch::Ambiguous);
    assert!(got.found().is_none());
}

#[tokio::test]
async fn a_proposed_and_a_confirmed_entry_are_still_ambiguous() {
    // Entry 1 is confirmed, entry 3 is a profile with the same address; a proposed duplicate of it is added.
    let d = sample();
    let _ = PersonLookup::propose(&d, &entry("Dup", "mailto:amara@example.org")).await;
    let got = PersonLookup::find_by_address(&d, &addr("mailto:amara@example.org")).await;
    assert_eq!(got.expect("answer"), AddressMatch::Ambiguous);
}

#[tokio::test]
async fn no_views_are_not_known() {
    assert_eq!(AddressMatch::from_views(Vec::new()), AddressMatch::NotKnown);
}

#[tokio::test]
async fn propose_goes_through_the_directory_and_is_idempotent() {
    let d = FakeDirectory::new();
    let one = PersonLookup::propose(&d, &entry("Newcomer", "mailto:new@example.org"))
        .await
        .expect("proposed");
    assert_eq!(one.art, PersonArt::Profile);
    let again = PersonLookup::propose(&d, &entry("Other", "mailto:new@example.org"))
        .await
        .expect("proposed");
    assert_eq!(one.id, again.id);
    let found = PersonLookup::find_by_address(&d, &addr("mailto:new@example.org")).await;
    assert_eq!(found.expect("answer"), AddressMatch::Found(one));
}

#[tokio::test]
async fn display_is_current_and_none_when_gone() {
    let d = sample();
    let shown = PersonLookup::display(&d, &sample_ref(1).expect("ref"))
        .await
        .expect("answer")
        .expect("shown");
    assert_eq!(shown.name(), "Amara Zolenko");
    assert_eq!(
        shown.second_line(),
        Some(addr("mailto:amara@example.org").canonical().as_str())
    );
    for n in [7, 8] {
        let gone = PersonLookup::display(&d, &sample_ref(n).expect("ref")).await;
        assert!(gone.expect("answer").is_none());
    }
}

#[tokio::test]
async fn works_through_a_trait_object() {
    let d = sample();
    let dir: &dyn fs_person_directory::PersonDirectory = &d;
    let got = PersonLookup::find_by_address(dir, &addr("mailto:tariq.lindqvist@example.org")).await;
    assert!(matches!(got, Ok(AddressMatch::Found(_))));
}

#[tokio::test]
async fn propose_at_an_ambiguous_address_is_refused_and_creates_nothing() {
    let d = sample();
    let amara = addr("mailto:amara@example.org");
    let before = PersonDirectory::find_by_address(&d, &amara)
        .await
        .expect("views")
        .len();
    assert!(before > 1, "the sample has more than one entry here");
    let got = PersonLookup::propose(&d, &entry("Dup", "mailto:amara@example.org")).await;
    assert!(
        matches!(got, Err(fs_person_directory::Error::AmbiguousAddress(_))),
        "{got:?}"
    );
    let after = PersonDirectory::find_by_address(&d, &amara)
        .await
        .expect("views")
        .len();
    assert_eq!(before, after, "nothing was created");
}

#[tokio::test]
async fn propose_at_an_unknown_address_creates_one_entry() {
    let d = FakeDirectory::new();
    let got = PersonLookup::propose(&d, &entry("New", "mailto:new@example.org")).await;
    let person = got.expect("created");
    let again = PersonLookup::find_by_address(&d, &addr("mailto:new@example.org")).await;
    assert_eq!(again.expect("answer"), AddressMatch::Found(person));
}
