//! The fixed names of the standard: remember keys, the three command keys, the notice texts, the codes, the observer and the offer.
//!
//! Pattern: Specification (rows ported from the tests of the old crate that need no facade).
//!
//! Intended mutants: a key with a double dot is accepted (`remember_keys_are_dotted_words`); a command key is changed
//! (`the_three_commands_have_their_keys`); a code is missing from `ALL` (`every_code_is_once_and_has_its_prefix`).

use fs_kernel_notification::{
    ActionId, CloseReason, Event, NoteId, NoticeText, NotificationCode, NotificationCommand,
    Observer, Offer, RememberKey, TextName, settings_action,
};
use fs_kernel_types::coded::ErrorCode;
use fs_kernel_types::contract_name::{CheckedName, CommandKey};

fn text(name: &str) -> TextName {
    TextName::new(name).unwrap()
}

#[test]
fn remember_keys_are_dotted_words() {
    for ok in ["fs.open.when-open", "program.tasks.look.contrast", "a.b"] {
        assert!(RememberKey::new(ok).is_ok(), "{ok}");
    }
    let long = format!("a.{}", "b".repeat(100));
    for bad in [
        "",
        "one",
        "A.b",
        "a..b",
        "a.b-",
        long.as_str(),
        "a.b.c.d.e.f.g.h.i",
    ] {
        assert_eq!(
            RememberKey::new(bad).unwrap_err().code(),
            NotificationCode::NameInvalid,
            "{bad:?}"
        );
    }
}

#[test]
fn the_three_commands_have_their_keys() {
    let keys: Vec<String> = NotificationCommand::ALL
        .iter()
        .map(|c| c.key().as_str().to_owned())
        .collect();
    assert_eq!(
        keys,
        [
            "notification.tell",
            "notification.ask",
            "notification.close"
        ]
    );
    for c in NotificationCommand::ALL {
        assert_eq!(NotificationCommand::from_key(&c.key()), Some(c));
    }
    let other = CommandKey::parse("notification.snooze").unwrap();
    assert_eq!(NotificationCommand::from_key(&other), None);
}

#[test]
fn the_notice_texts_are_names_and_each_once() {
    let mut names: Vec<String> = NoticeText::ALL
        .iter()
        .map(|t| t.name().as_str().to_owned())
        .collect();
    assert!(names.iter().all(|n| n.starts_with("notification-")));
    names.sort();
    names.dedup();
    assert_eq!(names.len(), NoticeText::ALL.len());
    assert_eq!(settings_action().as_str(), "settings");
}

#[test]
fn every_code_is_once_and_has_its_prefix() {
    let mut names: Vec<&str> = NotificationCode::ALL.iter().map(|c| c.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), NotificationCode::ALL.len(), "each code once");
    // the match in as_str is total: a new variant must be added to ALL (12 now)
    assert_eq!(NotificationCode::ALL.len(), 12);
    assert_eq!(NotificationCode::PREFIX, "notification-error-");
}

#[test]
fn a_closure_is_an_observer_and_an_offer_is_data() {
    use std::sync::{Arc, Mutex};
    let got: Arc<Mutex<Vec<Event>>> = Arc::default();
    let sink = Arc::clone(&got);
    let observer: Box<dyn Observer> =
        Box::new(move |e: &Event| sink.lock().unwrap().push(e.clone()));
    let event = Event::Closed {
        id: NoteId::new("n1").unwrap(),
        reason: CloseReason::Closed,
    };
    observer.on_event(&event);
    assert_eq!(*got.lock().unwrap(), [event]);
    let offer = Offer::Yes {
        where_key: text("setting-label-x"),
        words: vec![ActionId::new("now").unwrap()],
    };
    assert_ne!(offer, Offer::Unavailable);
}
