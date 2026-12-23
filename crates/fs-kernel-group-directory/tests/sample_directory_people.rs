//! The first people of the group sample are the people of the directory sample (one source of names).
//!
//! Pattern: none (tests). Red when a person goes back to an invented reference or name.

use fs_kernel_group_directory::sample;
use fs_kernel_person_directory::PersonLookup;
use fs_kernel_person_directory::{sample_name, sample_ref};

#[tokio::test]
async fn the_chair_the_deputy_the_lead_and_the_bot_are_directory_people() {
    let s = sample();
    for (key, n) in [
        ("Alice Chair", 1_u8),
        ("Bob Deputy", 10),
        ("Carol Lead", 12),
        ("Assistant Bot", 4),
    ] {
        let person = s.person(key).expect("person");
        let in_directory = sample_ref(n).expect("entry");
        assert_eq!(
            person.id, in_directory.id,
            "{key} keeps its directory reference"
        );
        let shown = s
            .people
            .display(&person)
            .await
            .expect("display")
            .expect("known");
        assert_eq!(
            Some(shown.name()),
            sample_name(n),
            "{key} shows the directory name"
        );
        assert_eq!(
            shown.second_line(),
            fs_kernel_person_directory::sample_address(n),
            "{key} has the directory address"
        );
    }
}

#[test]
fn the_other_people_stay_invented_here() {
    let s = sample();
    let gina = s.person("Gina Guest").expect("person");
    assert!((1..=12).filter_map(sample_ref).all(|p| p.id != gina.id));
}

#[tokio::test]
async fn propose_follows_the_lookup_rule_in_the_fake_too() {
    use fs_kernel_group_directory::FakePeople;
    use fs_kernel_person_directory::{AddressMatch, ContactAddress, Error, ProposeEntry};
    let people = FakePeople::new();
    let one = people.human("Twin Person");
    let address = ContactAddress::parse("mailto:twin.person@example.org").expect("address");
    let entry = |hint: &str| ProposeEntry {
        display_hint: hint.to_owned(),
        address: Some(address.clone()),
        origin: None,
    };
    // Known and unique: the existing reference, nothing created.
    assert_eq!(people.propose(&entry("x")).await.expect("known"), one);
    // Unknown: a new entry.
    let other = ContactAddress::parse("mailto:new.one@example.org").expect("address");
    let fresh = people
        .propose(&ProposeEntry {
            display_hint: "New One".to_owned(),
            address: Some(other.clone()),
            origin: None,
        })
        .await
        .expect("new");
    assert_eq!(
        people.find_by_address(&other).await.expect("find"),
        AddressMatch::Found(fresh)
    );
    // Ambiguous: refused, nothing created.
    let second = people.human("Twin Person");
    assert_ne!(one, second);
    let got = people.propose(&entry("x")).await;
    assert!(matches!(got, Err(Error::AmbiguousAddress(_))), "{got:?}");
    assert_eq!(
        people.find_by_address(&address).await.expect("find"),
        AddressMatch::Ambiguous
    );
}
