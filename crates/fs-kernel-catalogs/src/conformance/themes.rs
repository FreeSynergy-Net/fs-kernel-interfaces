//! Conformance rows of the theme contract: `themes.*`.
//!
//! Pattern: Template method - a fixed list of checks against the registry under test.

use fs_kernel_fixture_kit::Report;

use crate::themes::{StyleName, ThemeError, ThemeKind, ThemeRegistry, is_valid_name};

/// The rows of every [`ThemeRegistry`], for one kind it holds themes of (at least one theme listed).
///
/// * `themes.names-are-valid`: every listed name passes [`is_valid_name`], is not a part (`soft.light`), and the list is
///   sorted and has each name once.
/// * `themes.load-of-listed-name`: every listed name loads, or says why ([`ThemeError`]), and a loaded theme carries
///   the name asked.
/// * `themes.unknown-name-refused`: `absent`, a name the registry does not have, is [`ThemeError::NotFound`].
#[must_use]
pub fn run_themes(registry: &dyn ThemeRegistry, kind: ThemeKind, absent: &StyleName) -> Report {
    let mut report = Report::default();
    let names = registry.names(kind);
    report.ensure(!names.is_empty(), "themes.lists-something");
    let mut sorted = names.clone();
    sorted.sort();
    sorted.dedup();
    report.ensure(
        names
            .iter()
            .all(|n| is_valid_name(n.as_str()) && !n.is_part())
            && sorted == names,
        "themes.names-are-valid",
    );
    report.ensure(
        names.iter().all(|name| match registry.load(kind, name) {
            Ok(file) => file.name == *name,
            Err(ThemeError::NotFound(_)) => false,
            Err(_) => true,
        }),
        "themes.load-of-listed-name",
    );
    report.ensure(
        matches!(registry.load(kind, absent), Err(ThemeError::NotFound(_))),
        "themes.unknown-name-refused",
    );
    report
}
