//! The rules of a reading (`Reading::breaches`), the one place a command of an import is spelled (`Made::command`),
//! and the writer that holds a bound by construction.

use std::io::Write;

use fs_interfaces::object::{
    BoundedWriter, Made, NEVER_IMPORTED, ReadLimits, Reading, ReadingBreach,
};
use fs_kernel_formats::KindKey;

const WIDE: ReadLimits = ReadLimits::new(u64::MAX, usize::MAX);

fn reading(made: Vec<Made>) -> Reading {
    let mut reading = Reading::default();
    reading.made = made;
    reading
}

#[test]
fn a_reading_that_only_adds_to_itself_has_no_breach() {
    let good = reading(vec![
        Made::record(0).with("title", "a"),
        Made::added(1, "block.append", 0),
        Made::record(2),
        Made::added(3, "block.append", 2),
    ]);
    assert_eq!(good.breaches(&["create", "block.append"], WIDE), []);
    assert_eq!(Reading::default().breaches(&[], WIDE), []);
}

#[test]
fn words_that_take_away_or_touch_members_are_refused_even_when_a_list_names_them() {
    let generous = [
        "create",
        "delete",
        "purge",
        "restore",
        "move",
        "member.add",
        "block.delete",
        "card.move",
    ];
    for word in NEVER_IMPORTED.iter().copied().chain([
        "member.add",
        "member.remove",
        "block.delete",
        "card.move",
    ]) {
        let bad = reading(vec![Made::record(0), Made::added(1, word, 0)]);
        assert_eq!(
            bad.breaches(&generous, WIDE),
            [ReadingBreach::WordNeverImported(word.to_owned())],
            "{word}"
        );
    }
    // `remove` is not in the fixed list: it is refused because no kind declares it for import.
    let bad = reading(vec![Made::record(0), Made::added(1, "tag.remove", 0)]);
    assert_eq!(
        bad.breaches(&["create"], WIDE),
        [ReadingBreach::WordNotAllowed("tag.remove".to_owned())]
    );
}

#[test]
fn a_thing_is_added_only_to_an_earlier_thing_of_the_same_reading() {
    let later = reading(vec![Made::added(0, "block.append", 1), Made::record(1)]);
    assert_eq!(
        later.breaches(&["create", "block.append"], WIDE),
        [ReadingBreach::OntoUnknown(1)]
    );
    let itself = reading(vec![Made::added(0, "block.append", 0)]);
    assert_eq!(
        itself.breaches(&["block.append"], WIDE),
        [ReadingBreach::OntoUnknown(0)]
    );
    let twice = reading(vec![Made::record(4), Made::record(4)]);
    assert_eq!(
        twice.breaches(&["create"], WIDE),
        [ReadingBreach::PlaceTwice(4)]
    );
    let many = reading(vec![Made::record(0), Made::record(1)]);
    assert_eq!(
        many.breaches(&["create"], ReadLimits::new(u64::MAX, 1)),
        [ReadingBreach::TooMany]
    );
}

#[test]
fn the_command_of_a_made_thing_is_spelled_in_one_place_and_only_the_receiving_end_names_a_record() {
    let kind = KindKey::new("note").unwrap();
    let new = Made::record(0)
        .with("title", "a")
        .command(&kind, "Create", None);
    assert_eq!(
        (
            new.kind.as_str(),
            new.what.command.as_str(),
            &new.what.record
        ),
        ("note", "note.create", &None)
    );
    assert_eq!(new.what.args.len(), 1);
    let added = Made::added(1, "block.append", 0).command(
        &kind,
        "Add",
        Some("urn:uuid:made-by-the-module"),
    );
    assert_eq!(added.what.command, "note.block.append");
    assert_eq!(
        added.what.record.as_deref(),
        Some("urn:uuid:made-by-the-module")
    );
}

#[test]
fn a_bounded_writer_takes_its_bound_and_not_one_byte_more() {
    let mut out = BoundedWriter::new(Vec::new(), 5);
    out.write_all(b"abc").unwrap();
    out.write_all(b"de").unwrap();
    let refused = out.write_all(b"f").unwrap_err();
    assert_eq!(refused.kind(), std::io::ErrorKind::FileTooLarge);
    assert_eq!(out.into_inner(), b"abcde");
    let mut none = BoundedWriter::new(Vec::new(), 0);
    assert!(none.write_all(b"x").is_err() && none.write_all(b"").is_ok());
}
