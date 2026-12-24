//! The nine words of the signed protocol: a rename would break every signature made for it, so each word is pinned; the set is closed and exhaustive;
//! the list of what the guard serves as `guard.<word>` is one place.
//!
//! Pattern: Specification (a golden row of the bytes, a round trip). The enum is closed (not `non_exhaustive`), so the exhaustive match without a wildcard is also a row here.

use fs_kernel_guard_contract::{GuardMethod, ServedWord, UnknownMethod};

#[test]
fn the_nine_words_of_the_signed_bytes_are_pinned() {
    let words: Vec<&str> = GuardMethod::ALL.iter().map(|m| m.as_str()).collect();
    assert_eq!(
        words,
        [
            "invite",
            "release",
            "revoke",
            "stop",
            "reopen",
            "decide",
            "uninvite",
            "addDevice",
            "removeDevice"
        ]
    );
}

/// An exhaustive match WITHOUT a wildcard, outside the crate: a new word does not compile in a verifier until it is decided.
fn row(method: GuardMethod) -> usize {
    match method {
        GuardMethod::Invite => 0,
        GuardMethod::Release => 1,
        GuardMethod::Revoke => 2,
        GuardMethod::Stop => 3,
        GuardMethod::Reopen => 4,
        GuardMethod::Decide => 5,
        GuardMethod::Uninvite => 6,
        GuardMethod::AddDevice => 7,
        GuardMethod::RemoveDevice => 8,
    }
}

#[test]
fn all_lists_every_method_once_in_row_order_outside_the_crate() {
    for (at, method) in GuardMethod::ALL.into_iter().enumerate() {
        assert_eq!(row(method), at);
    }
}

#[test]
fn a_word_parses_back_to_its_method_and_nothing_else_does() {
    for method in GuardMethod::ALL {
        assert_eq!(GuardMethod::parse(method.as_str()), Ok(method));
    }
    for stray in [
        "",
        "Invite",
        "adddevice",
        "add-device",
        "stop ",
        "guard.stop",
    ] {
        assert_eq!(GuardMethod::parse(stray), Err(UnknownMethod), "{stray:?}");
    }
}

#[test]
fn the_served_words_are_exactly_the_six_guard_commands() {
    let served: Vec<&str> = GuardMethod::ALL
        .into_iter()
        .filter_map(GuardMethod::served_word)
        .map(ServedWord::as_str)
        .collect();
    assert_eq!(
        served,
        ["invite", "release", "revoke", "stop", "reopen", "uninvite"]
    );
    // The three that are not guard commands, by name: the messenger's action and the two local enrolments.
    for method in [
        GuardMethod::Decide,
        GuardMethod::AddDevice,
        GuardMethod::RemoveDevice,
    ] {
        assert!(method.served_word().is_none(), "{method:?}");
    }
}

#[test]
fn a_served_word_is_the_signed_word() {
    for method in GuardMethod::ALL {
        if let Some(word) = method.served_word() {
            assert_eq!(word.as_str(), method.as_str());
            assert_eq!(word.to_string(), method.as_str());
        }
    }
}
