//! Rules of the names read: the wire round trip, the agent word, one line per name, pages with a cursor, no fact field.
//!
//! Pattern: Contract test (the grammar of `people.names.get` / `people.names.find` and its kit row with a mutant).

use fs_kernel_decision::Answer;
use fs_kernel_person_directory::conformance::run_names_conformance;
use fs_kernel_person_directory::{
    DisplayName, NamesWireError, PersonName, PersonNamesAnswer, PersonNamesPage,
};
use fs_kernel_types::{BasicValue as _, PageCursor, Reference};

const A: &str = "urn:uuid:01a2728d-09e7-778a-bb28-93da3d82e57c";
const B: &str = "urn:uuid:01a2728d-09e7-778a-bb28-93da3d82e57d";

fn r(text: &str) -> Reference {
    Reference::parse(text).expect("a reference")
}

fn name(text: &str) -> DisplayName {
    DisplayName::new(text).expect("a name")
}

#[test]
fn get_round_trips_with_the_three_agent_words() {
    for (agent, word) in [
        (Answer::Yes, "yes"),
        (Answer::No, "no"),
        (Answer::Open, "unknown"),
    ] {
        let got = PersonNamesAnswer::new(r(A), name("Mia Owner"), agent);
        let text = got.encode();
        assert_eq!(text, format!("person={A}\nname=Mia Owner\nagent={word}"));
        assert_eq!(PersonNamesAnswer::parse(&text), Ok(got));
    }
}

#[test]
fn a_missing_or_malformed_agent_is_open_never_a_human() {
    for bad in [
        "",
        "agent=",
        "agent=NO",
        "agent=true",
        "agent=no no",
        "agent=no\nagent=no",
        "agent=unknown",
    ] {
        let text = format!("person={A}\nname=Mia\n{bad}");
        assert_eq!(
            PersonNamesAnswer::parse(&text).expect("parses").agent(),
            Answer::Open,
            "{bad:?}"
        );
    }
}

#[test]
fn a_value_is_everything_after_the_first_equals_sign() {
    let got =
        PersonNamesAnswer::parse(&format!("person={A}\nname=a=b=c\nagent=no")).expect("parses");
    assert_eq!(got.name().text(), "a=b=c");
}

#[test]
fn a_name_with_a_newline_is_one_line() {
    let n = name("Mia\nOwner\r\n  Two");
    assert_eq!(n.text(), "Mia Owner Two");
    let text = PersonNamesAnswer::new(r(A), n, Answer::No).encode();
    assert_eq!(text.lines().count(), 3);
    assert!(DisplayName::new(" \n\t ").is_none());
}

#[test]
fn a_get_answer_with_a_foreign_key_or_a_bad_part_is_refused() {
    for bad in [
        format!("person={A}\nname=Mia\nsupervised=no"),
        format!("person={A}\nname=Mia\nagent=no\nemail=x@y"),
        "name=Mia\nagent=no".to_owned(),
        format!("person={A}\nagent=no"),
        format!("person={A}\nname=Mia\nname=Mo"),
        "person=junk\nname=Mia".to_owned(),
        format!("person={A}\nname=Mia\n\nperson={B}\nname=Mo"),
        "garbage".to_owned(),
        String::new(),
    ] {
        assert!(PersonNamesAnswer::parse(&bad).is_err(), "{bad:?}");
    }
}

#[test]
fn find_pages_with_a_cursor_and_the_last_page_without() {
    let rows = vec![
        PersonName::new(r(A), name("Mia Owner")),
        PersonName::new(r(B), name("Noa")),
    ];
    let page = PersonNamesPage::new(rows.clone(), Some(PageCursor("abc 1".to_owned())));
    let text = page.encode();
    assert_eq!(
        text,
        format!("person={A}\nname=Mia Owner\n\nperson={B}\nname=Noa\n\ncursor=abc 1")
    );
    assert_eq!(PersonNamesPage::parse(&text), Ok(page));
    let last = PersonNamesPage::new(rows, None);
    assert!(!last.encode().contains("cursor"));
    assert_eq!(PersonNamesPage::parse(&last.encode()), Ok(last));
}

#[test]
fn an_empty_result_is_the_empty_text() {
    let empty = PersonNamesPage::new(Vec::new(), None);
    assert_eq!(empty.encode(), "");
    assert_eq!(PersonNamesPage::parse(""), Ok(empty));
}

#[test]
fn a_malformed_page_is_refused() {
    assert_eq!(
        PersonNamesPage::parse(&format!("person={A}\nname=Mia\nagent=no")),
        Err(NamesWireError::Line)
    );
    assert_eq!(
        PersonNamesPage::parse(&format!("person={A}")),
        Err(NamesWireError::Line)
    );
    assert_eq!(
        PersonNamesPage::parse("cursor="),
        Err(NamesWireError::Cursor)
    );
    assert_eq!(
        PersonNamesPage::parse(&format!("person={A}\nname=Mia\n\ncursor=a\ncursor=b")),
        Err(NamesWireError::Cursor)
    );
    assert!(PersonNamesPage::parse(&format!("person={A}\nname=\n")).is_err());
}

#[test]
fn the_kit_passes_a_good_answer_and_catches_a_fact_field() {
    let good_get = format!("person={A}\nname=Mia\nagent=no");
    let good_find = format!("person={A}\nname=Mia\n\ncursor=x");
    let ok = run_names_conformance(&good_get, &good_find);
    assert!(ok.failures().is_empty(), "{:?}", ok.failures());
    // mutants: a provider that leaks a fact field
    let leaky_get = format!("{good_get}\nsupervised=no");
    let leaky_find = format!("person={A}\nname=Mia\nagent=no");
    for (g, f) in [
        (leaky_get.as_str(), good_find.as_str()),
        (good_get.as_str(), leaky_find.as_str()),
    ] {
        let bad = run_names_conformance(g, f);
        assert!(
            !bad.failures().is_empty(),
            "mutant not caught: {g:?} / {f:?}"
        );
    }
}
