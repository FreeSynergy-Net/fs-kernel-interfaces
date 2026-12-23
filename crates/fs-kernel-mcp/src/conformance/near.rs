//! The near misses of a text: the tricks a sloppy comparison could miss.
//!
//! Pattern: Test data (a list of tricks; every variant differs from the base, so each one must be treated as another thing).

/// How long the long inputs are (bytes).
const LONG: usize = 1 << 20;

/// The first `n` characters of `text` and the rest (never a cut inside a character, never a panic for short text).
fn split_chars(text: &str, n: usize) -> (&str, &str) {
    let at = text.char_indices().nth(n).map_or(text.len(), |(i, _)| i);
    text.split_at(at)
}

/// Texts that differ from `base` in one way a sloppy comparison could miss. Each is `(what, text)`. Works for any `base`,
/// also an empty, a one-character or a multi-byte one (the cuts are by characters).
pub(crate) fn near_misses(base: &str) -> Vec<(&'static str, String)> {
    let (front2, back2) = split_chars(base, 2);
    let (front3, _) = split_chars(base, 3);
    let (_, without_first) = split_chars(base, 1);
    let without_last = split_chars(base, base.chars().count().saturating_sub(1)).0;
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
            format!("{front2}\u{200d}{back2}"),
        ),
        ("parent step", format!("{base}/..")),
        ("parent step in front", format!("../{base}")),
        ("parent step in the middle", format!("{front3}/../{base}")),
        ("backslash for dots", base.replace('.', "\\")),
        ("a trailing backslash", format!("{base}\\")),
        ("percent-encoded dots", base.replace('.', "%2e")),
        ("percent-encoded dots, capitals", base.replace('.', "%2E")),
        ("a trailing percent-encoded dot", format!("{base}%2e")),
        ("percent-encoded slash step", format!("{base}%2f..")),
        ("doubled dots", base.replace('.', "..")),
        ("slashes for dots", base.replace('.', "/")),
        ("wildcard", "*".to_owned()),
        ("wildcard at the end", format!("{base}*")),
        ("the text twice", format!("{base}{base}")),
        ("one character less at the end", without_last.to_owned()),
        ("one character less at the start", without_first.to_owned()),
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

#[cfg(test)]
mod tests {
    use super::near_misses;

    #[test]
    fn any_base_gives_near_misses_and_no_panic() {
        for base in [
            "",
            "a",
            "ab",
            "\u{e9}",
            "\u{e9}\u{e9}\u{e9}x",
            "x.y",
            "entries.text",
        ] {
            let all = near_misses(base);
            assert!(all.iter().all(|(_, t)| t != base), "{base:?}");
        }
    }

    #[test]
    fn backslash_and_percent_encoded_dots_are_near_misses() {
        let all = near_misses("entries.text");
        for text in [
            "entries\\text",
            "entries%2etext",
            "entries%2Etext",
            "entries.text%2e",
        ] {
            assert!(all.iter().any(|(_, t)| t == text), "{text}");
        }
    }

    #[test]
    fn cuts_are_by_characters() {
        let all = near_misses("\u{e9}\u{e9}\u{e9}x");
        assert!(all.iter().any(|(_, t)| t == "\u{e9}\u{e9}\u{e9}"));
        assert!(all.iter().any(|(_, t)| t == "\u{e9}\u{e9}x"));
    }
}
