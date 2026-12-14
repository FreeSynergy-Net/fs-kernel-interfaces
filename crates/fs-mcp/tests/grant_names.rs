//! `ToolName`, `PlacePath` and `Recipient`: empty, blank or malformed text makes none of them. Pattern: none (tests).
#![cfg(feature = "generated")]

use fs_kernel_mcp::serve::{Connection, ConnectionKey, PlacePath, Recipient, ToolName};

#[test]
fn a_tool_name_is_plain_text_and_nothing_else() {
    for text in ["", " ", "\t", "a b", "a\n", "\0", " a"] {
        assert!(ToolName::parse(text).is_none(), "{text:?}");
    }
    assert_eq!(ToolName::parse("tasks.add").unwrap().as_str(), "tasks.add");
}

#[test]
fn a_place_is_dotted_plain_steps() {
    for text in ["", ".", ".a", "a.", "a..b", " a", "a b", "a\0"] {
        assert!(PlacePath::parse(text).is_none(), "{text:?}");
    }
    let place = PlacePath::parse("entries.text").unwrap();
    assert_eq!(place.to_string(), "entries.text");
    assert_ne!(PlacePath::parse("entries"), Some(place));
}

#[test]
fn a_key_that_names_nobody_makes_no_recipient() {
    for holder in ["", " ", "\t"] {
        let key = ConnectionKey::verified(holder);
        assert!(Recipient::of_key(&key).is_none(), "{holder:?}");
        assert!(Connection::keyed(&key).recipient().is_none());
    }
    let key = ConnectionKey::verified("anna@example.org");
    assert_eq!(
        Connection::keyed(&key).recipient().unwrap().id(),
        "anna@example.org"
    );
}
