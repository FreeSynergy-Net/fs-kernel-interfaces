//! Rule 11c: a record that offers a command which declares `expect: required` carries its revision.
//!
//! Pattern: Template Method (one rule of the fixed list). Reads the DECLARED commands, so it fails closed only where a command says
//! `required` (an old word the reader does not know counts as required, [`Expect::is_required`](crate::Expect::is_required)).

use super::cx::Cx;
use crate::CommandKind;

/// Every row of every form whose `may` lists a record command with `expect` required has a non-empty `revision`
/// (without it a caller cannot send the revision it saw, and the check of the write is lost).
pub(crate) async fn revision_served(cx: &mut Cx<'_>) {
    let needing: Vec<String> = cx
        .fx
        .commands()
        .into_iter()
        .filter(|c| c.kind == CommandKind::Record && c.expect.is_required())
        .map(|c| c.key.to_string())
        .collect();
    if needing.is_empty() {
        return;
    }
    for reach in cx.reaches() {
        let Ok(page) = cx.page_at(&reach, &[], 100).await else {
            continue;
        };
        cx.ensure(
            page.rows
                .iter()
                .filter(|r| r.may.iter().any(|m| needing.contains(m)))
                .all(|r| !r.revision.is_empty()),
            &reach.row(
                "11c a record that offers an `expect: required` command carries its `revision`",
            ),
        );
    }
}
