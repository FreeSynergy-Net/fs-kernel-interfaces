//! The generator rule: a malformed generator is refused where it is parsed, so it never reaches a provider and never
//! matches anything in a scope.
//!
//! Pattern: Rule (one function, `Ok` or the reason). The parser is a parameter so a test can hand in a broken one (the
//! mutant of this rule) and see it caught.

use super::fixture::{Check, want};
use crate::generator_name::GeneratorName;
use fs_kernel_types::contract_name::PROVIDER_NAME_MAX;

/// Text no generator may be, with a word for the failure message.
fn malformed() -> Vec<(String, &'static str)> {
    vec![
        (String::new(), "empty"),
        ("a/b".into(), "path separator"),
        ("a\\b".into(), "backslash"),
        ("../capture".into(), "traversal"),
        (".capture".into(), "leading dot"),
        ("capture\0".into(), "NUL"),
        ("cap\u{7}ture".into(), "control character"),
        ("cap\u{85}ture".into(), "C1 control character"),
        ("cap\nture".into(), "line break"),
        ("cap ture".into(), "blank"),
        (" capture".into(), "leading blank"),
        ("capture\u{202E}".into(), "bidi override"),
        ("c\u{430}pture".into(), "lookalike letter"),
        ("*".into(), "wildcard"),
        ("x".repeat(PROVIDER_NAME_MAX + 1), "over-long"),
    ]
}

/// A generator parses only if it is well formed: `accepts` is the parser of the provider's edge (`GeneratorName::new`
/// for the kit), answering whether it took the text.
///
/// # Errors
/// The reason, naming the first text that was wrongly accepted or refused.
pub fn generator_rule(accepts: &dyn Fn(&str) -> bool) -> Check {
    for (text, why) in malformed() {
        want(
            !accepts(&text),
            &format!("a generator that is {why} must be refused"),
        )?;
    }
    for good in ["capture", "net.example.scanner", "a-b_c", "x"] {
        want(accepts(good), &format!("{good:?} must be a generator"))?;
    }
    want(
        accepts(&"x".repeat(PROVIDER_NAME_MAX)),
        "the longest generator must be accepted",
    )
}

/// The rule on the real type.
pub(super) fn generator_name() -> Check {
    generator_rule(&|t| GeneratorName::new(t).is_ok())
}
