//! `object::Format`: the rules every format keeps (`run_format`), against a small format of lines and against
//! formats that break one rule each.
#![cfg(feature = "conformance")]

use std::io::{Read, Write};

use fs_interfaces::object::{
    Command, Format, FormatProblem, Keyed, LeftOut, Node, ReadLimits, Reading, Written, run_format,
};
use fs_kernel_formats::{FormatSpec, KindKey, MediaType, Openness};

/// How a test format departs from the rules.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flaw {
    None,
    /// Reads anything, also what is not its format.
    Gullible,
    /// Makes commands for another kind than the one asked.
    Stray,
    /// Works past the bound of commands.
    Unbounded,
    /// Fills a kind it did not declare.
    Greedy,
}

/// One note per line; the first line must be `#notes`. Reads only (a closed format in this test).
struct Lines {
    spec: FormatSpec,
    flaw: Flaw,
}

impl Lines {
    fn new(flaw: Flaw) -> Self {
        let mut spec = FormatSpec::new(MediaType::new("text/x-test-notes").expect("a media type"));
        spec.reads = true;
        spec.shapes.push(KindKey::new("note").expect("a kind"));
        spec.open = Openness::Reference;
        spec.open_reason.push_str("defined by this test");
        Self { spec, flaw }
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
            .take(limits.bytes)
            .read_to_string(&mut text)
            .map_err(|e| FormatProblem::Io(e.to_string()))?;
        let mut lines = text.lines();
        if lines.next() != Some("#notes") && self.flaw != Flaw::Gullible && !text.is_empty() {
            return Err(FormatProblem::NotThisFormat);
        }
        let kind = if self.flaw == Flaw::Stray {
            "task"
        } else {
            into.as_str()
        };
        let mut reading = Reading::default();
        for line in lines {
            if line.starts_with('!') {
                reading
                    .left_out
                    .push(LeftOut::new(line, "a mark this model does not know"));
                continue;
            }
            if reading.commands.len() >= limits.commands && self.flaw != Flaw::Unbounded {
                return Err(FormatProblem::TooLarge);
            }
            let key = format!("{kind}.create");
            reading
                .commands
                .push(Command::new(kind, "Create", &key).arg("title", line));
        }
        Ok(reading)
    }

    fn write(&self, _: &Node, _: &mut dyn Write) -> Result<Written, FormatProblem> {
        Err(FormatProblem::NotOffered)
    }
}

const SAMPLE: &[u8] = b"#notes\nbuy bread\n!secret mark\ncall Ada\n";
const GARBAGE: &[u8] = b"\x00\x01 not notes at all\n";

fn failures(flaw: Flaw) -> Vec<String> {
    run_format(&Lines::new(flaw), SAMPLE, GARBAGE).failures
}

#[test]
fn an_honest_format_keeps_every_rule() {
    let report = run_format(&Lines::new(Flaw::None), SAMPLE, GARBAGE);
    assert_eq!(report.failures, Vec::<String>::new());
    assert_eq!(report.checked, 11);
}

#[test]
fn what_cannot_be_carried_is_listed_not_dropped() {
    let kind = KindKey::new("note").unwrap();
    let reading = Lines::new(Flaw::None)
        .read(&mut &*SAMPLE, &kind, ReadLimits::new(u64::MAX, usize::MAX))
        .unwrap();
    assert_eq!(reading.commands.len(), 2);
    assert_eq!(
        reading.left_out,
        [LeftOut::new(
            "!secret mark",
            "a mark this model does not know"
        )]
    );
    assert_eq!(reading.commands[0].what.command, "note.create");
    assert_eq!(FormatProblem::TooLarge.code(), "format-too-large");
}

#[test]
fn each_broken_rule_turns_the_suite_red() {
    assert_eq!(
        failures(Flaw::Gullible),
        ["garbage is refused, never read as something"]
    );
    assert_eq!(
        failures(Flaw::Stray),
        ["every command is for the kind that was asked"]
    );
    assert_eq!(
        failures(Flaw::Unbounded),
        ["with a bound of zero commands the reading stops as too large"]
    );
    assert_eq!(
        failures(Flaw::Greedy),
        ["a kind that is not declared is not offered"]
    );
}

#[test]
fn a_declaration_with_a_fault_or_another_key_is_red() {
    let mut odd = Lines::new(Flaw::None);
    odd.spec.open_reason.clear();
    assert_eq!(
        run_format(&odd, SAMPLE, GARBAGE).failures,
        ["the declaration has no fault"]
    );
}
