//! Pattern: Template method – the fixed rules every [`Format`] keeps, run by each format package against its own
//! object. Test equipment: only with the cargo feature `conformance`.
//!
//! It follows the ROWS, not semver: a new row is meant to break every fixture.

use fs_kernel_formats::{CheckedName, FeatureName, KindKey};

use super::{Format, FormatProblem, Node, ReadLimits, convert_checked};
use crate::module::Declaration;
use fs_kernel_fixture_kit::Report;

/// The rules of every [`Format`]. `sample` is a real file of the format that makes at least one thing for the first
/// kind of the declaration; `garbage` is bytes that are not the format; `declared` is the declaration of the module of
/// that kind (its import words are the commands declared for import).
///
/// Rules: the key is the media type of the declaration and the declaration has no fault; a kind that is not declared
/// is not offered (read); a format that does not write does not write, one that does not read does not read; the
/// reading of the sample breaks no rule of a reading ([`Reading::breaches`](super::Reading::breaches): only words declared for import
/// nothing that takes away or touches members, every place once, `onto` only earlier places); the same bytes
/// give the same reading; told a bound of zero things the format stops as too large; from an empty reader nothing is
/// made; garbage is refused, never read as something; a conversion that needs a feature the declaration does not list is
/// refused before anything is read.
#[must_use]
pub fn run_format(
    format: &dyn Format,
    sample: &[u8],
    garbage: &[u8],
    declared: &Declaration,
) -> Report {
    let mut report = Report::default();
    let spec = format.spec();
    let wide = ReadLimits::new(u64::MAX, usize::MAX);
    report.ensure(
        format.key() == spec.media_type.as_str(),
        "the key is the media type of the declaration",
    );
    report.ensure(spec.faults().is_empty(), "the declaration has no fault");
    if let Ok(undeclared) = KindKey::parse("conformance.not-a-kind") {
        report.ensure(
            format.read(&mut &*sample, &undeclared, wide) == Err(FormatProblem::NotOffered),
            "a kind that is not declared is not offered",
        );
    }
    // A file that requires a feature the declaration does not list is never converted, and nothing is read from it.
    if let Some(unlisted) = FeatureName::new("conformance.not-a-feature") {
        let mut out = Vec::new();
        let mut src = sample;
        report.ensure(
            convert_checked(format, &[unlisted], &mut src, &mut out, wide)
                == Err(FormatProblem::NotOffered)
                && out.is_empty()
                && src.len() == sample.len(),
            "a feature the declaration does not list is refused, and nothing is read or written",
        );
    }
    let mut sink = Vec::new();
    let any_tree = Node::new(spec.shapes.first().map_or("", KindKey::as_str), "");
    if !spec.writes {
        report.ensure(
            format.write(&any_tree, &mut sink) == Err(FormatProblem::NotOffered) && sink.is_empty(),
            "a format that does not write writes nothing",
        );
    }
    let Some(kind) = spec.shapes.first() else {
        return report;
    };
    if !spec.reads {
        report.ensure(
            format.read(&mut &*sample, kind, wide) == Err(FormatProblem::NotOffered),
            "a format that does not read reads nothing",
        );
        return report;
    }
    let first = format.read(&mut &*sample, kind, wide);
    report.ensure(
        first.as_ref().is_ok_and(|r| !r.made.is_empty()),
        "the sample makes at least one thing",
    );
    if let Ok(reading) = &first {
        let breaches = reading.breaches(kind, declared, wide);
        report.ensure(
            breaches.is_empty(),
            &format!("the reading only adds, and only to itself: {breaches:?}"),
        );
    }
    report.ensure(
        first == format.read(&mut &*sample, kind, wide),
        "the same bytes give the same reading",
    );
    report.ensure(
        format.read(&mut &*sample, kind, ReadLimits::new(u64::MAX, 0))
            == Err(FormatProblem::TooLarge),
        "told a bound of zero things the format stops as too large",
    );
    report.ensure(
        format
            .read(&mut std::io::empty(), kind, wide)
            .map_or(true, |r| r.made.is_empty()),
        "from an empty reader nothing is made",
    );
    report.ensure(
        matches!(
            format.read(&mut &*garbage, kind, wide),
            Err(FormatProblem::NotThisFormat | FormatProblem::Broken(_))
        ),
        "garbage is refused, never read as something",
    );
    report
}
