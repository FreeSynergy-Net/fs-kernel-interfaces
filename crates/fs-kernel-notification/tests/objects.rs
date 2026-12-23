//! The value objects: names are words, a message keeps the code of another crate and masks its values, a question needs a button,
//! the three command keys, the notice texts.
//!
//! Pattern: Specification (rows ported from the tests `names.rs` and `ids_and_rules.rs` of the old crate that need no facade).
//!
//! Intended mutants: a name with upper case, a slash or `..` is accepted (`names_are_words`); a message from a code loses its
//! parameters (`a_message_keeps_the_code_of_another_crate`); redacting keeps a text value (`redacting_masks_...`); a question without
//! a button is accepted (`a_question_needs_a_button_and_ids_are_unique`).

use fs_kernel_notification::{
    Action, ActionId, Category, CloseReason, MASK, Message, NoteId, Notification, NotificationCode,
    ParamName, Remember, RememberKey, RememberTarget, Scope, TextName, Urgency,
};
use fs_kernel_types::coded::{Coded, Param};

fn text(name: &str) -> TextName {
    TextName::new(name).unwrap()
}

fn param(name: &str) -> ParamName {
    ParamName::new(name).unwrap()
}

fn act(id: &str) -> Action {
    Action::new(
        ActionId::new(id).unwrap(),
        Message::new(text(&format!("button-{id}"))),
    )
}

#[test]
fn names_are_words() {
    for ok in ["n1", "a", "later", "a-b-c", "x9"] {
        assert!(NoteId::new(ok).is_ok(), "{ok}");
        assert!(ActionId::new(ok).is_ok());
        assert!(Category::new(ok).is_ok());
        assert!(Scope::new(ok).is_ok());
        assert!(TextName::new(ok).is_ok());
        assert!(ParamName::new(ok).is_ok());
    }
    let long = "x".repeat(65);
    for bad in [
        "",
        "N1",
        "a b",
        "../x",
        "a/b",
        "a..b",
        "-a",
        "a-",
        "a--b",
        "ü",
        long.as_str(),
    ] {
        for r in [
            NoteId::new(bad).map(|_| ()),
            ActionId::new(bad).map(|_| ()),
            Category::new(bad).map(|_| ()),
            Scope::new(bad).map(|_| ()),
            TextName::new(bad).map(|_| ()),
            ParamName::new(bad).map(|_| ()),
        ] {
            assert_eq!(
                r.unwrap_err().code(),
                NotificationCode::NameInvalid,
                "{bad:?}"
            );
        }
    }
}

#[test]
fn a_message_keeps_the_code_of_another_crate() {
    let code = Coded::new(NotificationCode::UnknownId)
        .with_text("id", "n1")
        .with_number("n", 3)
        .erase();
    let m = Message::from_code(&code).unwrap();
    assert_eq!(m.key().as_str(), "notification-error-unknown-id");
    let got: Vec<(&str, &Param)> = m.params().map(|(k, v)| (k.as_str(), v)).collect();
    assert_eq!(
        got,
        [("id", &Param::Text("n1".into())), ("n", &Param::Number(3))]
    );
    let bad = Coded::new(NotificationCode::UnknownId)
        .with_text("Bad Key", "x")
        .erase();
    assert_eq!(
        Message::from_code(&bad).unwrap_err().code(),
        NotificationCode::NameInvalid
    );
}

#[test]
fn redacting_masks_the_values_and_keeps_the_names_and_the_text() {
    let m = Message::new(text("hello"))
        .with_text(param("name"), "Maria")
        .with_number(param("n"), 2);
    let r = m.redacted();
    assert_eq!(r.key().as_str(), "hello");
    let mask = Param::Text(MASK.into());
    let got: Vec<(&str, &Param)> = r.params().map(|(k, v)| (k.as_str(), v)).collect();
    assert_eq!(got, [("name", &mask), ("n", &Param::Number(2))]);
    assert_eq!(m.params().count(), 2, "the original is untouched");
    assert_eq!(
        m.params().next().map(|(k, v)| (k.as_str(), v)),
        Some(("name", &Param::Text("Maria".into())))
    );
    let n = Notification::ask(
        Message::new(text("q")).with_text(param("who"), "Maria"),
        vec![act("now")],
    )
    .unwrap();
    let red = n.redacted();
    assert_eq!(
        red.title.params().next().map(|(_, v)| v),
        Some(&Param::Text(MASK.into()))
    );
}

#[test]
fn a_question_needs_a_button_and_ids_are_unique() {
    let title = || Message::new(text("q"));
    assert_eq!(
        Notification::ask(title(), vec![]).unwrap_err().code(),
        NotificationCode::ActionsInvalid
    );
    assert_eq!(
        Notification::ask(title(), vec![act("a"), act("a")])
            .unwrap_err()
            .code(),
        NotificationCode::ActionsInvalid
    );
    let q = Notification::ask(title(), vec![act("a"), act("b")]).unwrap();
    assert!(q.is_question());
    // a message may have buttons too, but not the same id twice
    let tell = Notification::tell(title()).action(act("a")).unwrap();
    assert!(!tell.is_question());
    assert!(tell.clone().action(act("a")).is_err());
    // the fields are public: a question emptied afterwards is found again by the check the facade runs
    let mut emptied = q;
    emptied.actions.clear();
    assert_eq!(
        emptied.check_actions().unwrap_err().code(),
        NotificationCode::ActionsInvalid
    );
}

#[test]
fn the_builder_keeps_what_it_is_told_and_the_box_can_be_dropped() {
    let key = RememberKey::new("fs.open.when-open").unwrap();
    let n = Notification::ask(Message::new(text("q")), vec![act("now")])
        .unwrap()
        .urgency(Urgency::Critical)
        .category(Category::new("error").unwrap())
        .replaces(NoteId::new("n1").unwrap())
        .scope(Scope::new("view").unwrap())
        .remember(Remember::new(key.clone(), RememberTarget::default()));
    assert_eq!(n.urgency, Urgency::Critical);
    assert_eq!(n.replaces.as_ref().map(NoteId::as_str), Some("n1"));
    assert_eq!(n.remembering().map(|r| &r.key), Some(&key));
    assert_eq!(
        n.remembering().map(|r| r.target),
        Some(RememberTarget::AllPrograms)
    );
    assert!(n.without_remember().remembering().is_none());
}

#[test]
fn urgency_and_close_reason_have_their_names() {
    for u in [Urgency::Low, Urgency::Normal, Urgency::Critical] {
        assert_eq!(Urgency::parse(u.as_str()), Some(u));
    }
    assert_eq!(Urgency::parse("urgent"), Some(Urgency::Critical));
    assert_eq!(Urgency::parse("loud"), None);
    let names: Vec<&str> = [
        CloseReason::Expired,
        CloseReason::Dismissed,
        CloseReason::Closed,
        CloseReason::Undefined,
    ]
    .map(CloseReason::as_str)
    .into();
    assert_eq!(names, ["expired", "dismissed", "closed", "undefined"]);
}
