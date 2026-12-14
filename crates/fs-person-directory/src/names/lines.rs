//! The one reader of `key=value` lines and the blocks between blank lines.
//!
//! Pattern: Adapter (text at the edge -> blocks of fields; the grammar of every names answer is read here only).

use super::NamesWireError;

/// One block: the fields between two blank lines, in order.
pub(super) type Block<'a> = Vec<(&'a str, &'a str)>;

/// Split a text into blocks. A line is `key=value`, the value is everything after the FIRST `=` (not trimmed, only a trailing
/// `\r` goes); a blank line ends a block (a run of blank lines is one end). A line without `=` is refused.
pub(super) fn blocks(text: &str) -> Result<Vec<Block<'_>>, NamesWireError> {
    let mut out: Vec<Block<'_>> = Vec::new();
    let mut open = Block::new();
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.is_empty() {
            if !open.is_empty() {
                out.push(std::mem::take(&mut open));
            }
            continue;
        }
        open.push(line.split_once('=').ok_or(NamesWireError::Line)?);
    }
    if !open.is_empty() {
        out.push(open);
    }
    Ok(out)
}

/// The value of `key` when it occurs exactly once in the block.
pub(super) fn once<'a>(block: &Block<'a>, key: &str) -> Option<&'a str> {
    let mut all = block.iter().filter(|(k, _)| *k == key).map(|(_, v)| *v);
    let first = all.next()?;
    all.next().is_none().then_some(first)
}
