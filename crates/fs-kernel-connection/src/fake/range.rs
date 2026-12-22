//! What the recorded server answers to a `Range` request, and what a good client accepts of it.
//!
//! Pattern: Adapter - the server side is recorded behaviour; `accept` is the check every implementation must make.

use super::recorded::{Answer, RangeBehaviour};
use crate::{ByteRange, FetchRefusal};

/// What the server sent: the bytes and the `Content-Range` it claimed (first, last, total), if any.
struct Sent {
    body: Vec<u8>,
    claimed: Option<(u64, u64, u64)>,
}

fn serve(answer: &Answer, range: ByteRange) -> Result<Sent, FetchRefusal> {
    let total = answer.body.len() as u64;
    if range.start() >= total {
        return Err(FetchRefusal::RangeNotSatisfiable);
    }
    let end = (range.start() + range.length()).min(total);
    let cut = |from: u64, to: u64| {
        let at = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
        answer
            .body
            .get(at(from)..at(to))
            .unwrap_or_default()
            .to_vec()
    };
    Ok(match answer.range {
        RangeBehaviour::Honour => Sent {
            body: cut(range.start(), end),
            claimed: Some((range.start(), end - 1, total)),
        },
        RangeBehaviour::Ignore => Sent {
            body: answer.body.clone(),
            claimed: None,
        },
        RangeBehaviour::Short => {
            let to = (end - 1).max(range.start());
            Sent {
                body: cut(range.start(), to),
                claimed: Some((range.start(), to.saturating_sub(1), total)),
            }
        }
        RangeBehaviour::Mismatch => Sent {
            body: cut(range.start(), end),
            claimed: Some((range.start() + 1, end, total)),
        },
    })
}

/// The bytes of `range` from the recorded server, or the refusal a good client gives: the answer must carry a `Content-Range`
/// that starts where asked, matches the bytes it holds, and holds exactly the bytes asked (fewer only at the end of the file).
pub(super) fn answer_range(answer: &Answer, range: ByteRange) -> Result<Vec<u8>, FetchRefusal> {
    let sent = serve(answer, range)?;
    let total = answer.body.len() as u64;
    let Some((first, last, claimed_total)) = sent.claimed else {
        return Err(FetchRefusal::BadRange);
    };
    let wanted = range.length().min(total - range.start());
    let holds = sent.body.len() as u64;
    let consistent = first == range.start()
        && claimed_total == total
        && last.checked_sub(first).map(|d| d + 1) == Some(holds);
    if !consistent || holds != wanted {
        return Err(FetchRefusal::BadRange);
    }
    Ok(sent.body)
}
