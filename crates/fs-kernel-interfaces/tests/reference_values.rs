//! The parse rules of the values of a reference by name, and who may become a candidate (RN-3). Written with AI help
//! (Claude Sonnet 5.5).

use fs_kernel_interfaces::module::{AbsentReason, Candidate, Named, RecordId, TargetType};

#[test]
fn a_target_type_is_the_word_as_written_and_never_empty() {
    assert!(TargetType::parse("").is_none());
    let person = TargetType::parse("Person").expect("a word");
    assert_eq!(person.as_str(), "Person");
    assert_ne!(Some(person), TargetType::parse("person"), "no case folding");
}

#[test]
fn a_record_id_is_opaque_and_never_empty() {
    assert!(RecordId::parse("").is_none());
    let id = RecordId::parse("urn:uuid:1").expect("an id");
    assert_eq!(id.as_str(), "urn:uuid:1");
}

#[test]
fn an_absent_reason_is_never_empty() {
    assert!(AbsentReason::parse("").is_none());
    let why = AbsentReason::parse("task.absent.search").expect("a word id");
    assert_eq!(why.as_str(), "task.absent.search");
}

#[test]
fn only_a_shown_name_makes_a_candidate() {
    let id = RecordId::parse("urn:uuid:1").expect("an id");
    assert!(Candidate::new(id.clone(), Named::Gone).is_none());
    assert!(Candidate::new(id.clone(), Named::NotShown).is_none());
    let shown = Named::shown("Ada");
    let candidate = Candidate::new(id.clone(), shown.clone()).expect("a shown name");
    assert_eq!(candidate.id(), &id);
    assert_eq!(candidate.named(), &shown);
}
