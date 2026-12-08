//! A refusal built from a reason or read from the wire never says anything half-filled, and its readers hold that for a
//! refusal built the 0.6 way too.

use fs_interfaces::decision::{
    ConditionHeld, NeedKey, Needed, Pending, ProblemKind, ReasonCode, Status, Why,
};
use fs_interfaces::module::{
    ChangeKind, ChangeRef, Conflict, FieldClash, NamedKind, Origin, Refusal, kinds,
};
use fs_interfaces::object::Keyed;
use fs_types::Utc;
use fs_types::contract_name::{CheckedName, KindName};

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

fn parts(no: &Refusal) -> (String, u16, &str) {
    (no.kind().key().to_owned(), no.status().code(), no.detail())
}

fn said<'a>(word: &str, status: u16, detail: &'a str) -> (String, u16, &'a str) {
    (word.to_owned(), status, detail)
}

fn clash() -> Conflict {
    Conflict::new(
        ChangeRef::new(
            "a",
            "o",
            "r2",
            "r1",
            Origin::new("p", "", "", ""),
            ChangeKind::Update,
            Utc::from_millis(0),
        ),
        vec![FieldClash::new("title", "secret", "mine")],
    )
}

#[test]
fn a_reason_gives_kind_status_and_code() {
    let why = Because("legal");
    let no = Refusal::saying(&why, why.code().as_str());
    assert_eq!(parts(&no), said("legal", 451, "not-the-owner"));
    assert!(no.clash().is_none());
    let told = Refusal::saying(&Because("legal"), "why");
    assert_eq!(parts(&told), said("legal", 451, "why"));
    assert_eq!(
        parts(&Refusal::saying(&kinds::LOOP, "")),
        said("loop", 508, "")
    );
}

#[test]
fn a_kind_with_a_broken_word_is_internal_and_carries_nothing() {
    for word in ["", " ", "Forbidden", "a b", "a\nb", "forbidden-", "kind:x"] {
        let no = Refusal::saying(&Because(word), "secret");
        assert_eq!(parts(&no), said("internal", 500, ""), "{word:?}");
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
        assert_eq!(parts(&no), said("internal", 500, ""), "{word:?} {status}");
        assert!(no.clash().is_none(), "{word:?} {status}");
    }
    for (word, status) in [("forbidden", 400), ("store", 599), ("conflict", 422)] {
        let no = Refusal::from_wire(word, status, "why", Some(clash()));
        assert_eq!(parts(&no), said(word, status, "why"));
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
    assert_eq!(parts(&no), said("conflict", 409, "changed since"));
    no.clash_mut().expect("typed").fields[0].current.clear();
    assert_eq!(no.clash().expect("typed").fields[0].current, "");
    assert_eq!(parts(&no), said("conflict", 409, "changed since"));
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
    assert_eq!(all.len(), 30);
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
        said("not-yet", 409, "holder.confirm,kind:Membership,until:1500")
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
    let hidden = said("not-shown", 403, "");
    let internal = said("internal", 500, "");
    let secret = "record 42 exists, you are not the owner";
    for (no, left) in [
        (Refusal::saying(&FOREIGN, secret), hidden.clone()),
        (
            Refusal::saying(&Because("not-shown"), secret),
            hidden.clone(),
        ),
        (Refusal::saying(&kinds::NOT_SHOWN, "x"), hidden.clone()),
        (
            Refusal::from_wire("not-shown", 403, secret, Some(clash())),
            hidden.clone(),
        ),
        (
            Refusal::from_wire("not-shown", 500, secret, Some(clash())),
            hidden.clone(),
        ),
        (
            Refusal::from_wire("not-shown", 200, secret, Some(clash())),
            hidden.clone(),
        ),
        (Refusal::saying(&FAILED, secret), internal.clone()),
        (Refusal::saying(&MASKED, secret), internal.clone()),
        (Refusal::saying(&kinds::INTERNAL, "x"), internal.clone()),
        (
            Refusal::from_wire("store", 500, secret, Some(clash())),
            internal.clone(),
        ),
        (
            Refusal::from_wire("conflict", 500, secret, Some(clash())),
            internal.clone(),
        ),
        (
            Refusal::from_wire("internal", 409, secret, Some(clash())),
            internal.clone(),
        ),
    ] {
        assert_eq!(parts(&no), left);
        // The old fields hold nothing either: whoever still reads them is not told more.
        #[allow(deprecated)] // This is the proof about the deprecated fields.
        let kept = (no.detail.is_empty(), no.conflict.is_none());
        assert_eq!(kept, (true, true));
        assert!(no.clash().is_none());
    }
}

#[test]
#[allow(deprecated)] // The 0.6 way of building and the old fields are what is held against the readers here.
fn the_readers_hold_the_rules_for_a_refusal_built_the_old_way() {
    let secret = "store path /x";
    for (old, left) in [
        (Refusal::of("store", 500, secret), said("internal", 500, "")),
        (
            Refusal::of("not-shown", 404, secret),
            said("not-shown", 403, ""),
        ),
        (
            Refusal::of("Forbidden", 403, secret),
            said("internal", 500, ""),
        ),
        (Refusal::default(), said("internal", 500, "")),
        (
            Refusal::of("forbidden", 403, "why"),
            said("forbidden", 403, "why"),
        ),
    ] {
        assert_eq!(parts(&old), left, "{old:?}");
    }
    // The old fields and the old constructor behave as before.
    let old = Refusal::of("store", 500, secret);
    assert_eq!(
        (old.kind.as_str(), old.status, old.detail.as_str()),
        ("store", 500, secret)
    );
    // A conflict put on another kind is not shown, and can still be cut down.
    let mut smuggled = Refusal::forbidden("why");
    smuggled.conflict = Some(clash());
    assert!(smuggled.clash().is_none());
    smuggled
        .clash_mut()
        .expect("still there to be cut")
        .fields
        .clear();
    assert_eq!(smuggled.conflict.expect("kept").fields, Vec::new());
}
