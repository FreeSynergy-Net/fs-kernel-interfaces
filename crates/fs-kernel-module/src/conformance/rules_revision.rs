//! Rule 11c: a record that offers a command which declares `expect: required` carries its revision.
//!
//! Pattern: Template Method (one rule of the fixed list). Reads the DECLARED commands, so it fails closed only where a command says
//! `required` (an old word the reader does not know counts as required, [`Expect::is_required`](crate::Expect::is_required)).

use super::cx::{Cx, Row};
use crate::CommandKind;
use fs_kernel_interfaces::module::RevisionToken;

/// Does the row serve a revision the host can send back as `Invocation.expect`? The wire text becomes the token through the ONE
/// parse (`RevisionToken::from_wire_text`): an empty text is no token, so a module can never serve an empty revision as a token.
fn serves_token(row: &Row) -> bool {
    RevisionToken::from_wire_text(&row.revision).is_some()
}

/// Every row of every form whose `may` lists a record command with `expect` required serves a revision that is a token
/// (empty = none is refused; without it a caller cannot send the revision it saw, and the check of the write is lost).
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
                .all(serves_token),
            &reach.row(
                "11c a record that offers an `expect: required` command carries its `revision`",
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Row, serves_token};

    fn row(revision: &str) -> Row {
        Row {
            revision: revision.to_owned(),
            ..Row::default()
        }
    }

    #[test]
    fn a_row_with_no_revision_serves_no_token() {
        assert!(!serves_token(&row("")));
    }

    #[test]
    fn a_row_with_a_revision_text_serves_a_token() {
        assert!(serves_token(&row("1")));
        assert!(serves_token(&row("rev-7")));
    }
}
