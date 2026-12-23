//! The actor kind of a reference and of a view: the coarsest kind that is certainly true, and the AI mark first.

use fs_kernel_person_directory::{
    ActorKindKey, BasicValue, EntryState, HasActorKind, PersonArt, PersonRef, PersonView,
    Reference, Revision,
};

fn reference(art: PersonArt) -> PersonRef {
    PersonRef {
        id: Reference::parse("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01").expect("an IRI"),
        art,
        abzug: None,
    }
}

#[test]
fn a_reference_never_claims_more_than_it_knows() {
    let kind = |art| reference(art).actor_kind();
    assert_eq!(kind(PersonArt::Person), ActorKindKey::person());
    assert_eq!(kind(PersonArt::Profile), ActorKindKey::profile());
    assert_eq!(kind(PersonArt::Group), ActorKindKey::group());
    assert_eq!(kind(PersonArt::Organization), ActorKindKey::group());
}

#[test]
fn the_ai_mark_wins_over_the_coarse_word() {
    let mut view = PersonView {
        person: reference(PersonArt::Person),
        display: "Sample".into(),
        sort_key: "sample".into(),
        address: None,
        state: EntryState::Confirmed,
        ai: false,
        describes: None,
        avatar: None,
        rev: Revision(1),
    };
    assert_eq!(view.actor_kind(), ActorKindKey::person());
    view.ai = true;
    assert_eq!(view.actor_kind(), ActorKindKey::ai());
}
