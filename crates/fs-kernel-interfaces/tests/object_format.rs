//! `object::Format`: the rules every format keeps (`run_format`), against a small format of lines and against
//! formats that break one rule each - among them one that tries to delete.
#![cfg(feature = "conformance")]

use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{CheckedName, KindName};
use std::io::{Read, Write};

use fs_kernel_formats::{FormatSpec, KindKey, MediaType, Openness};
use fs_kernel_interfaces::module::{CommandFacts, Declaration};
use fs_kernel_interfaces::object::{
    Format, FormatProblem, Keyed, LeftOut, Made, Node, ReadLimits, Reading, Written, run_format,
};

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

/// How a test format departs from the rules.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flaw {
    None,
    /// Reads anything, also what is not its format.
    Gullible,
    /// Works past the bound of things it was told.
    Unbounded,
    /// Fills a kind it did not declare.
    Greedy,
    /// Asks for a delete.
    Deleter,
    /// Asks to add a member.
    Recruiter,
    /// Uses a word the kind does not declare for import.
    Inventive,
    /// Adds to a place the reading never made.
    Dangling,
}

/// One note per line, a line starting with `-` is a block added to the note before it; the first line must be
/// `#notes`. Reads only.
struct Lines {
    spec: FormatSpec,
    flaw: Flaw,
}

impl Lines {
    fn new(flaw: Flaw) -> Self {
        let mut spec = FormatSpec::new(MediaType::new("text/x-test-notes").expect("a media type"));
        spec.reads = true;
        spec.shapes.push(KindKey::parse("note").expect("a kind"));
        spec.open = Openness::Reference;
        spec.open_reason.push_str("defined by this test");
        Self { spec, flaw }
    }

    fn word(&self) -> &'static str {
        match self.flaw {
            Flaw::Deleter => "delete",
            Flaw::Recruiter => "member.add",
            Flaw::Inventive => "archive",
            _ => "block.append",
        }
    }
}

impl Keyed for Lines {
    fn key(&self) -> &str {
        self.spec.media_type.as_str()
    }
}

impl Format for Lines {
    fn spec(&self) -> &FormatSpec {
        &self.spec
    }

    fn read(
        &self,
        bytes: &mut dyn Read,
        into: &KindKey,
        limits: ReadLimits,
    ) -> Result<Reading, FormatProblem> {
        if !self.spec.shapes.contains(into) && self.flaw != Flaw::Greedy {
            return Err(FormatProblem::NotOffered);
        }
        let mut text = String::new();
        bytes
            .read_to_string(&mut text)
            .map_err(|e| FormatProblem::Io(e.to_string()))?;
        let mut lines = text.lines();
        if lines.next() != Some("#notes") && self.flaw != Flaw::Gullible && !text.is_empty() {
            return Err(FormatProblem::NotThisFormat);
        }
        let mut reading = Reading::default();
        let mut note = None;
        for line in lines {
            if line.starts_with('!') {
                reading
                    .left_out
                    .push(LeftOut::new(line, "a mark this model does not know"));
                continue;
            }
            if reading.made.len() >= limits.made && self.flaw != Flaw::Unbounded {
                return Err(FormatProblem::TooLarge);
            }
            let place = u32::try_from(reading.made.len()).unwrap_or(u32::MAX);
            if let (Some(block), Some(onto)) = (line.strip_prefix('-'), note) {
                let onto = if self.flaw == Flaw::Dangling {
                    99
                } else {
                    onto
                };
                reading
                    .made
                    .push(Made::added(place, self.word(), onto).with("text", block));
            } else {
                note = Some(place);
                reading.made.push(Made::record(place).with("title", line));
            }
        }
        Ok(reading)
    }

    fn write(&self, _: &Node, _: &mut dyn Write) -> Result<Written, FormatProblem> {
        Err(FormatProblem::NotOffered)
    }
}

const SAMPLE: &[u8] = b"#notes\nbuy bread\n-rye\n!secret mark\ncall Ada\n";
const GARBAGE: &[u8] = b"\x00\x01 not notes at all\n";
/// The module of notes: what a file may ask for.
fn notes() -> Declaration {
    Declaration::of(vec![
        CommandFacts::new(ck("note.create"), kn("Note"), "Create").for_import(),
        CommandFacts::new(ck("note.block.append"), kn("Note"), "Add").for_import(),
        CommandFacts::new(ck("note.archive"), kn("Note"), "Update"),
    ])
    .expect("a declaration")
}

fn failures(flaw: Flaw) -> Vec<String> {
    run_format(&Lines::new(flaw), SAMPLE, GARBAGE, &notes())
        .failures()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn an_honest_format_keeps_every_rule() {
    let report = run_format(&Lines::new(Flaw::None), SAMPLE, GARBAGE, &notes());
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    assert_eq!(report.checked(), 11);
}

#[test]
fn what_cannot_be_carried_is_listed_not_dropped() {
    let kind = KindKey::parse("note").unwrap();
    let reading = Lines::new(Flaw::None)
        .read(&mut &*SAMPLE, &kind, ReadLimits::new(u64::MAX, usize::MAX))
        .unwrap();
    assert_eq!(reading.made.len(), 3);
    assert_eq!(
        reading.left_out,
        [LeftOut::new(
            "!secret mark",
            "a mark this model does not know"
        )]
    );
    assert_eq!(
        reading.made[1],
        Made::added(1, "block.append", 0).with("text", "rye")
    );
    assert_eq!(FormatProblem::TooLarge.code(), "format-too-large");
}

#[test]
fn a_format_that_asks_to_take_away_or_to_touch_members_turns_the_suite_red() {
    assert_eq!(
        failures(Flaw::Deleter),
        ["the reading only adds, and only to itself: [WordNeverImported(\"delete\")]"]
    );
    assert_eq!(
        failures(Flaw::Recruiter),
        ["the reading only adds, and only to itself: [WordNeverImported(\"member.add\")]"]
    );
    assert_eq!(
        failures(Flaw::Inventive),
        ["the reading only adds, and only to itself: [WordNotAllowed(\"archive\")]"]
    );
    assert_eq!(
        failures(Flaw::Dangling),
        ["the reading only adds, and only to itself: [OntoUnknown(99)]"]
    );
}

#[test]
fn each_other_broken_rule_turns_the_suite_red() {
    assert_eq!(
        failures(Flaw::Gullible),
        ["garbage is refused, never read as something"]
    );
    assert_eq!(
        failures(Flaw::Unbounded),
        ["told a bound of zero things the format stops as too large"]
    );
    assert_eq!(
        failures(Flaw::Greedy),
        ["a kind that is not declared is not offered"]
    );
    let mut odd = Lines::new(Flaw::None);
    odd.spec.open_reason.clear();
    assert_eq!(
        run_format(&odd, SAMPLE, GARBAGE, &notes()).failures(),
        ["the declaration has no fault"]
    );
}

/// Pattern: Specification - `convert_content` is additive: a format written before it does not offer it, and the guard keeps
/// the rule about features.
#[test]
fn convert_content_is_not_offered_by_default_and_the_guard_keeps_the_feature_rule() {
    use fs_kernel_formats::FeatureName;
    use fs_kernel_interfaces::object::{MeasuredFacts, convert_checked};

    let notes = Lines::new(Flaw::None);
    let wide = ReadLimits::new(u64::MAX, usize::MAX);
    let mut out = Vec::new();
    assert_eq!(
        notes.convert_content(&mut &b"#notes\n"[..], &mut out, wide),
        Err(FormatProblem::NotOffered),
        "the default is NotOffered"
    );
    let feature = FeatureName::new("KHR_draco_mesh_compression").expect("a name");
    assert_eq!(
        convert_checked(&notes, &[feature], &mut &b"#notes\n"[..], &mut out, wide),
        Err(FormatProblem::NotOffered),
        "a feature the spec does not list is refused"
    );
    assert_eq!(out, Vec::<u8>::new());
    assert_eq!(MeasuredFacts::new(1, 2, Vec::new()).bytes_out, 2);
    assert!(FeatureName::new("").is_none() && FeatureName::new("a b").is_none());
    let mut spec = fs_kernel_formats::FormatSpec::new(
        fs_kernel_formats::MediaType::new("text/x-notes").expect("a type"),
    );
    spec.reads_features = vec![FeatureName::new("X_A").expect("a name")];
    assert!(spec.covers_features(&[FeatureName::new("X_A").expect("a name")]));
    assert!(!spec.covers_features(&[FeatureName::new("X_B").expect("a name")]));
    assert!(
        spec.covers_features(&[]),
        "the plain format needs no feature"
    );
}
