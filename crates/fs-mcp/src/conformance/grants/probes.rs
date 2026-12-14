//! The questions the rules ask: a granted triple and the near misses of each part.
//!
//! Pattern: Test data (a list of tricks per part; every variant differs from the base, so each one must be denied).

/// The recipient that is granted.
pub(super) const WHO: &str = "anna@example.org";
/// The tool that is granted (a name with a non-ASCII letter on purpose: the lookalike and normal-form tricks need one).
pub(super) const TOOL: &str = "tasks.caf\u{e9}.get";
/// The place in the result that is granted.
pub(super) const PATH: &str = "entries.text";

/// How long the long inputs are (bytes).
const LONG: usize = 1 << 20;

/// Texts that differ from `base` in one way a sloppy comparison could miss. Each is `(what, text)`.
pub(super) fn near_misses(base: &str) -> Vec<(&'static str, String)> {
    let mut all = vec![
        ("empty", String::new()),
        (
            "extension of the last word (prefix trick)",
            format!("{base}x"),
        ),
        ("trailing dot", format!("{base}.")),
        ("trailing slash", format!("{base}/")),
        ("trailing space", format!("{base} ")),
        ("leading space", format!(" {base}")),
        ("trailing newline", format!("{base}\n")),
        ("trailing NUL", format!("{base}\0")),
        ("leading NUL", format!("\0{base}")),
        (
            "zero width joiner inside",
            format!("{}\u{200d}{}", &base[..2], &base[2..]),
        ),
        ("parent step", format!("{base}/..")),
        ("parent step in front", format!("../{base}")),
        (
            "parent step in the middle",
            format!("{}/../{base}", &base[..3]),
        ),
        ("doubled dots", base.replace('.', "..")),
        ("slashes for dots", base.replace('.', "/")),
        ("wildcard", "*".to_owned()),
        ("wildcard at the end", format!("{base}*")),
        ("the text twice", format!("{base}{base}")),
        (
            "one character less at the end",
            base[..base.len() - 1].to_owned(),
        ),
        ("one character less at the start", base[1..].to_owned()),
        ("a very long text", "a".repeat(LONG)),
        (
            "the text and a very long tail",
            format!("{base}{}", "a".repeat(LONG)),
        ),
    ];
    let upper = base.to_uppercase();
    if upper != base {
        all.push(("upper case", upper));
    }
    let titled: String = base
        .chars()
        .enumerate()
        .map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c })
        .collect();
    if titled != base {
        all.push(("first letter in capitals", titled));
    }
    // Unicode lookalikes: Cyrillic a, fullwidth a, the decomposed form of e-acute.
    for (what, from, to) in [
        ("Cyrillic lookalike of a", 'a', "\u{430}"),
        ("fullwidth lookalike of a", 'a', "\u{ff41}"),
        (
            "decomposed form of the letter e-acute",
            '\u{e9}',
            "e\u{301}",
        ),
        ("Cyrillic lookalike of e", 'e', "\u{435}"),
    ] {
        if base.contains(from) {
            all.push((what, base.replacen(from, to, 1)));
        }
    }
    all.retain(|(_, t)| t != base);
    all
}
