//! A refusal is built from a reason or read from the wire, and never says anything half-filled.

use fs_kernel_interfaces::decision::{
    ConditionHeld, NeedKey, Needed, Pending, ProblemKind, ReasonCode, Status, Why,
};
use fs_kernel_interfaces::module::{
    ChangeKind, ChangeRef, Conflict, FieldClash, NamedKind, Refusal, kinds,
};
use fs_kernel_interfaces::object::{CheckedName, Keyed, KindName};
use fs_kernel_types::{BasicValue as _, ChangeOrigin, Reference, Utc};

/// A kind of a module's own, with a key nothing checked yet.
struct Own(&'static str);

impl Keyed for Own {
    fn key(&self) -> &str {
        self.0
    }
}

impl ProblemKind for Own {
    fn status(&self) -> Status {
        Status::fixed(451)
    }
}

#[derive(Debug)]
struct Because(&'static str);

impl Why for Because {
    fn kind(&self) -> &'static dyn ProblemKind {
        Box::leak(Box::new(Own(self.0)))
    }

    fn code(&self) -> ReasonCode {
        ReasonCode::fixed("not-the-owner")
    }
}

fn parts(no: &Refusal) -> (&str, u16, &str) {
    (no.kind().key(), no.status().code(), no.detail())
}

fn clash() -> Conflict {
    Conflict::new(
        ChangeRef::new(
            "a",
            "o",
            "r2",
            "r1",
            ChangeOrigin::new(
                Some(Reference::parse("urn:uuid:1").expect("a person")),
                "",
                "",
                "",
            )
            .expect("an origin"),
            ChangeKind::Update,
            Utc::from_millis(0),
        ),
        vec![FieldClash::new("title", "secret", "mine")],
    )
}

#[test]
fn a_reason_gives_kind_status_and_code() {
    let no = Refusal::of(&Because("legal"));
    assert_eq!(parts(&no), ("legal", 451, "not-the-owner"));
    assert!(no.clash().is_none());
    let said = Refusal::saying(&Because("legal"), "why");
    assert_eq!(parts(&said), ("legal", 451, "why"));
    assert_eq!(
        parts(&Refusal::of(&kinds::FORBIDDEN)),
        ("forbidden", 403, "forbidden")
    );
    assert_eq!(parts(&Refusal::saying(&kinds::LOOP, "")), ("loop", 508, ""));
}

#[test]
fn a_kind_with_a_broken_word_is_internal_and_carries_nothing() {
    for word in ["", " ", "Forbidden", "a b", "a\nb", "forbidden-", "kind:x"] {
        let no = Refusal::saying(&Because(word), "secret");
        assert_eq!(parts(&no), ("internal", 500, ""), "{word:?}");
        assert_eq!(Refusal::of(&Because(word)), no, "{word:?}");
    }
}

#[test]
fn a_half_filled_wire_answer_is_internal_and_carries_nothing() {
    for (word, status) in [
        ("", 403),
        (" ", 403),
        ("forbidden", 0),
        ("forbidden", 200),
        ("forbidden", 399),
        ("forbidden", 600),
    ] {
        let no = Refusal::from_wire(word, status, "secret", Some(clash()));
        assert_eq!(parts(&no), ("internal", 500, ""), "{word:?} {status}");
        assert!(no.clash().is_none(), "{word:?} {status}");
    }
    for (word, status) in [("forbidden", 400), ("store", 599), ("conflict", 422)] {
        let no = Refusal::from_wire(word, status, "why", Some(clash()));
        assert_eq!(parts(&no), (word, status, "why"));
        assert!(
            no.clash().is_none(),
            "a conflict stays only on conflict 409"
        );
    }
    let no = Refusal::from_wire("conflict", 409, "why", Some(clash()));
    assert_eq!(no.clash(), Some(&clash()));
}

#[test]
fn a_conflict_can_be_cut_but_not_relabelled() {
    let mut no = Refusal::conflict("changed since", clash());
    assert_eq!(parts(&no), ("conflict", 409, "changed since"));
    no.clash_mut().expect("typed").fields[0].current.clear();
    assert_eq!(no.clash().expect("typed").fields[0].current, "");
    assert_eq!(parts(&no), ("conflict", 409, "changed since"));
    assert!(Refusal::forbidden("x").clash_mut().is_none());
}

#[test]
fn is_asks_word_and_status() {
    const OTHER: &NamedKind = &NamedKind::fixed("forbidden", 404);
    let no = Refusal::forbidden("why");
    assert!(no.is(kinds::FORBIDDEN));
    assert!(!no.is(kinds::NOT_SHOWN), "same status, other word");
    assert!(!no.is(OTHER), "same word, other status");
}

#[test]
fn the_registry_holds_every_kind_once() {
    let all = kinds::registry();
    assert_eq!(all.len(), 31);
    for (word, status) in [
        ("forbidden", 403),
        ("not-shown", 403),
        ("not-yet", 409),
        ("condition-held", 409),
        ("condition-not-met", 409),
        ("unknown-kind", 404),
        ("internal", 500),
        ("gone", 410),
        ("rejected", 422),
        ("not-set-up-yet", 503),
    ] {
        let kind = all.get(word).expect(word);
        assert_eq!(kind.status().code(), status, "{word}");
    }
    assert_eq!(ConditionHeld.key(), "condition-held");
}

#[test]
fn not_yet_names_what_to_wait_for() {
    let pending = Pending::missing(Needed::of(NeedKey::fixed("holder.confirm")))
        .and(Pending::missing(Needed::change_of(
            KindName::parse("Membership").expect("kind"),
        )))
        .and(Pending::until(Utc::from_millis(1500)));
    assert_eq!(
        parts(&Refusal::not_yet(&pending)),
        ("not-yet", 409, "holder.confirm,kind:Membership,until:1500")
    );
    let many = (0..20).fold(Pending::until(Utc::from_millis(7)), |all, n| {
        let key = NeedKey::parse(&format!("fact.n{n}")).expect("key");
        all.and(Pending::missing(Needed::of(key)))
    });
    let detail = Refusal::not_yet(&many).detail().to_owned();
    assert_eq!(detail.split(',').count(), 17, "16 things and the time");
    assert!(detail.ends_with(",until:7"));
}

#[test]
fn the_words_that_say_nothing_carry_nothing() {
    const FOREIGN: &NamedKind = &NamedKind::fixed("not-shown", 404);
    const FAILED: &NamedKind = &NamedKind::fixed("store", 500);
    const MASKED: &NamedKind = &NamedKind::fixed("internal", 403);
    let hidden = ("not-shown", 403, "");
    let internal = ("internal", 500, "");
    let secret = "record 42 exists, you are not the owner";
    for (no, left) in [
        (Refusal::saying(&FOREIGN, secret), hidden),
        (Refusal::saying(&Because("not-shown"), secret), hidden),
        (Refusal::of(&Because("not-shown")), hidden),
        (Refusal::of(&kinds::NOT_SHOWN), hidden),
        (
            Refusal::from_wire("not-shown", 403, secret, Some(clash())),
            hidden,
        ),
        (
            Refusal::from_wire("not-shown", 500, secret, Some(clash())),
            hidden,
        ),
        (
            Refusal::from_wire("not-shown", 200, secret, Some(clash())),
            hidden,
        ),
        (Refusal::saying(&FAILED, secret), internal),
        (Refusal::of(&FAILED), internal),
        (Refusal::saying(&MASKED, secret), internal),
        (Refusal::saying(&kinds::INTERNAL, "x"), internal),
        (Refusal::of(&kinds::INTERNAL), internal),
        (
            Refusal::from_wire("store", 500, secret, Some(clash())),
            internal,
        ),
        (
            Refusal::from_wire("conflict", 500, secret, Some(clash())),
            internal,
        ),
        (
            Refusal::from_wire("internal", 409, secret, Some(clash())),
            internal,
        ),
    ] {
        assert_eq!(parts(&no), left);
        assert!(no.clash().is_none());
    }
}
