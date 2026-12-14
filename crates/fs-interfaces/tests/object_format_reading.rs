//! The rules of a reading (`Reading::breaches`), the way to its commands (`Reading::checked`), and the writer that
//! holds a bound by construction.

use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{CheckedName, KindName};
use std::io::Write;

use fs_kernel_formats::KindKey;
use fs_kernel_interfaces::module::{CommandFacts, Declaration};
use fs_kernel_interfaces::object::{
    BoundedWriter, LeftOut, Made, NEVER_IMPORTED, ReadLimits, Reading, ReadingBreach,
};

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

const WIDE: ReadLimits = ReadLimits::new(u64::MAX, usize::MAX);

fn note() -> KindKey {
    KindKey::parse("note").unwrap()
}

/// A declaration that allows the words `words` of notes for import.
fn importing(words: &[&str]) -> Declaration {
    let facts = words.iter().map(|word| {
        CommandFacts::new(ck(&format!("note.{word}")), kn("Note"), "Create").for_import()
    });
    Declaration::of(facts.collect()).unwrap()
}

fn reading(made: Vec<Made>) -> Reading {
    let mut reading = Reading::default();
    reading.made = made;
    reading
}

fn breaches(reading: &Reading, words: &[&str]) -> Vec<ReadingBreach> {
    reading.breaches(&note(), &importing(words), WIDE)
}

#[test]
fn a_reading_that_only_adds_to_itself_has_no_breach() {
    let good = reading(vec![
        Made::record(0).with("title", "a"),
        Made::added(1, "block.append", 0),
        Made::record(2),
        Made::added(3, "block.append", 2),
    ]);
    assert_eq!(breaches(&good, &["create", "block.append"]), []);
    assert_eq!(breaches(&Reading::default(), &[]), []);
}

#[test]
fn words_that_take_away_or_touch_members_are_refused_even_when_a_module_declares_them() {
    let generous = [
        "create",
        "delete",
        "purge",
        "restore",
        "move",
        "member.add",
        "member.remove",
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
            breaches(&bad, &generous),
            [ReadingBreach::WordNeverImported(word.to_owned())],
            "{word}"
        );
    }
}

#[test]
fn only_a_word_declared_for_import_of_this_kind_passes() {
    let declared = Declaration::of(vec![
        CommandFacts::new(ck("note.create"), kn("Note"), "Create").for_import(),
        CommandFacts::new(ck("note.tag.remove"), kn("Note"), "Remove"),
        CommandFacts::new(ck("card.block.append"), kn("Card"), "Add").for_import(),
    ])
    .unwrap();
    // declared without `import`, declared for another kind only, not declared at all
    for word in ["tag.remove", "block.append", "archive"] {
        let bad = reading(vec![Made::record(0), Made::added(1, word, 0)]);
        let refused = [ReadingBreach::WordNotAllowed(word.to_owned())];
        assert_eq!(bad.breaches(&note(), &declared, WIDE), refused, "{word}");
        assert_eq!(
            bad.checked(&note(), &declared, WIDE).unwrap_err(),
            refused,
            "one such word refuses the whole reading: {word}"
        );
    }
}

#[test]
fn a_thing_is_added_only_to_an_earlier_thing_of_the_same_reading() {
    let words = ["create", "block.append"];
    let later = reading(vec![Made::added(0, "block.append", 1), Made::record(1)]);
    assert_eq!(breaches(&later, &words), [ReadingBreach::OntoUnknown(1)]);
    let itself = reading(vec![Made::added(0, "block.append", 0)]);
    assert_eq!(breaches(&itself, &words), [ReadingBreach::OntoUnknown(0)]);
    let twice = reading(vec![Made::record(4), Made::record(4)]);
    assert_eq!(breaches(&twice, &words), [ReadingBreach::PlaceTwice(4)]);
    // past the bound nothing else is looked at
    let many = reading(vec![Made::record(0), Made::record(0)]);
    assert_eq!(
        many.breaches(&note(), &importing(&words), ReadLimits::new(u64::MAX, 1)),
        [ReadingBreach::TooMany]
    );
}

#[test]
fn a_checked_reading_makes_the_commands_the_module_declared() {
    let declared = Declaration::of(vec![
        CommandFacts::new(ck("note.create"), kn("Note"), "Create").for_import(),
        CommandFacts::new(ck("note.block.append"), kn("Note"), "Add").for_import(),
    ])
    .unwrap();
    let mut proposal = reading(vec![
        Made::record(0).with("title", "a"),
        Made::added(1, "block.append", 0),
    ]);
    proposal.left_out.push(LeftOut::new("x", "unknown"));
    let checked = proposal.checked(&note(), &declared, WIDE).unwrap();
    assert_eq!(checked.left_out(), [LeftOut::new("x", "unknown")]);
    let steps: Vec<_> = checked.steps().collect();
    assert_eq!(steps.len(), 2);

    // a new record names no record, whatever the receiving end would answer
    let new = steps[0].command(|_| Some("urn:uuid:other".into())).unwrap();
    assert_eq!(
        (
            new.kind.as_str(),
            new.activity.as_str(),
            new.what.command.as_str(),
            &new.what.record
        ),
        ("Note", "Create", "note.create", &None)
    );
    assert_eq!(new.what.args.len(), 1);

    let added = steps[1]
        .command(|place| (place == 0).then(|| "urn:uuid:made-by-the-module".into()))
        .unwrap();
    assert_eq!(
        (added.kind.as_str(), added.what.command.as_str()),
        ("Note", "note.block.append")
    );
    assert_eq!(
        added.what.record.as_deref(),
        Some("urn:uuid:made-by-the-module")
    );
    // the module did not make the thing it is added to: not sent, never without a record
    assert!(steps[1].command(|_| None).is_none());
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
