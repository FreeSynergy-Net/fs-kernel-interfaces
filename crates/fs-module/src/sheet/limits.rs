//! The ceilings of a sheet read from an untrusted package: floors in code, checked before the parse (bytes, nesting) and right after it (counts), before anything walks the rows.
//!
//! Pattern: Specification (security FLOORS no profile may weaken, CLAUDE.md §7a.10: stricter yes, weaker never).

use super::fields::rows;
use super::problem::SheetProblem;
use toml::{Table, Value};

/// The most bytes of a `commands.toml` that is read.
pub const SHEET_BYTES_MAX: usize = 1024 * 1024;
/// The deepest nesting in the text: brackets (`[`, `{`) and the segments of a dotted key or table header.
pub const SHEET_DEPTH_MAX: usize = 32;
/// The most `[[commands]]` rows.
pub const SHEET_COMMANDS_MAX: usize = 1000;
/// The most `[[kinds]]` rows.
pub const SHEET_KINDS_MAX: usize = 200;
/// The most own fields of one kind.
pub const SHEET_FIELDS_MAX: usize = 500;
/// The most `extends` entries of one kind.
pub const SHEET_EXTENDS_MAX: usize = 16;

fn too_large(about: String) -> SheetProblem {
    SheetProblem::new("sheet-too-large", about)
}

/// The deepest nesting in the text: open brackets (`[`, `{`) AND the segments of a dotted key or table header (`a.b.c = 1`, `[a.b.c]`), which nest without any bracket. Outside strings and comments; a plain byte scan, no parse, and it stops as soon as the ceiling is passed.
fn depth_of(text: &str) -> usize {
    let mut open: Vec<u8> = Vec::new();
    let (mut deepest, mut dots, mut key_mode) = (0_usize, 0_usize, true);
    let (mut quote, mut escaped, mut comment) = (None::<u8>, false, false);
    for b in text.bytes() {
        if comment {
            comment = b != b'\n';
            if comment {
                continue;
            }
        } else if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if b == b'\\' && q == b'"' {
                escaped = true;
            } else if b == q || b == b'\n' {
                quote = None;
            }
            continue;
        }
        match b {
            b'#' => comment = true,
            b'"' | b'\'' => quote = Some(b),
            b'[' => {
                open.push(b);
            }
            b'{' => {
                open.push(b);
                (key_mode, dots) = (true, 0);
            }
            b']' => {
                open.pop();
            }
            b'}' => {
                open.pop();
                key_mode = false;
            }
            b',' if open.last() == Some(&b'{') => (key_mode, dots) = (true, 0),
            b'=' => key_mode = false,
            b'.' if key_mode => dots += 1,
            b'\n' if open.is_empty() => (key_mode, dots) = (true, 0),
            _ => {}
        }
        deepest = deepest.max(open.len()).max(dots + 1);
        if deepest > SHEET_DEPTH_MAX {
            return deepest;
        }
    }
    deepest
}

/// The byte and nesting ceilings, checked BEFORE the text is parsed.
pub(crate) fn check_text(text: &str) -> Result<(), SheetProblem> {
    if text.len() > SHEET_BYTES_MAX {
        return Err(too_large(format!(
            "the sheet is longer than {SHEET_BYTES_MAX} bytes"
        )));
    }
    if depth_of(text) > SHEET_DEPTH_MAX {
        return Err(too_large(format!(
            "the sheet nests deeper than {SHEET_DEPTH_MAX} (brackets or key segments)"
        )));
    }
    Ok(())
}

/// The count ceilings, checked on the parsed table before any row is walked.
pub(crate) fn check_counts(doc: &Table) -> Result<(), SheetProblem> {
    let count = |key: &str| doc.get(key).and_then(Value::as_array).map_or(0, Vec::len);
    if count("commands") > SHEET_COMMANDS_MAX {
        return Err(too_large(format!(
            "more than {SHEET_COMMANDS_MAX} commands"
        )));
    }
    if count("kinds") > SHEET_KINDS_MAX {
        return Err(too_large(format!("more than {SHEET_KINDS_MAX} kinds")));
    }
    for (index, kind) in rows(doc, "kinds").enumerate() {
        let of = |key: &str| kind.get(key).and_then(Value::as_array).map_or(0, Vec::len);
        if of("field") > SHEET_FIELDS_MAX {
            return Err(too_large(format!(
                "kind row {index}: more than {SHEET_FIELDS_MAX} fields"
            )));
        }
        if of("extends") > SHEET_EXTENDS_MAX {
            return Err(too_large(format!(
                "kind row {index}: more than {SHEET_EXTENDS_MAX} extends"
            )));
        }
    }
    Ok(())
}

/// Line and column (from 1) of a byte offset: where a TOML error stands, said without the text of the line.
pub(crate) fn place_of(text: &str, offset: usize) -> (usize, usize) {
    let before = &text.as_bytes()[..offset.min(text.len())];
    let line = before.split(|b| *b == b'\n').count();
    let column = before.iter().rev().take_while(|b| **b != b'\n').count() + 1;
    (line, column)
}
