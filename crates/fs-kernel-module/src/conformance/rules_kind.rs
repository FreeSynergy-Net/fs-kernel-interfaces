//! Rule 11d: a record row carries its kind.
//!
//! Pattern: Template Method (one rule of the fixed list). The kit does not know which kind a form's records have (a form
//! declaration names no record kind), so the rule asks what it can: every row names a kind that parses as a [`KindName`], and
//! every row of one form names the same one.

use super::cx::{Cx, Row};
use fs_kernel_interfaces::object::{CheckedName, KindName};

/// The kind of every row, or `None` when one row names no kind, a kind that is no [`KindName`], or rows disagree.
fn one_kind(rows: &[Row]) -> Option<KindName> {
    let mut found: Option<KindName> = None;
    for row in rows {
        let kind = KindName::parse(&row.kind).ok()?;
        if found.as_ref().is_some_and(|first| *first != kind) {
            return None;
        }
        found = Some(kind);
    }
    found
}

/// Every form that answers rows serves a kind on every row, the same on all of them.
pub(crate) async fn kind_served(cx: &mut Cx<'_>) {
    for reach in cx.reaches() {
        let Ok(page) = cx.page_at(&reach, &[], 100).await else {
            continue;
        };
        if page.rows.is_empty() {
            continue;
        }
        cx.ensure(
            one_kind(&page.rows).is_some(),
            &reach.row("11d a record row carries its kind"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Row, one_kind};

    fn row(kind: &str) -> Row {
        Row {
            kind: kind.to_owned(),
            ..Row::default()
        }
    }

    #[test]
    fn a_row_with_no_kind_is_refused() {
        assert!(one_kind(&[row("Card"), row("")]).is_none());
    }

    #[test]
    fn a_kind_that_is_no_kind_name_is_refused() {
        assert!(one_kind(&[row("not a kind!")]).is_none());
    }

    #[test]
    fn rows_of_two_kinds_in_one_form_are_refused() {
        assert!(one_kind(&[row("Card"), row("Note")]).is_none());
    }

    #[test]
    fn rows_that_name_the_same_kind_pass() {
        assert!(one_kind(&[row("Card"), row("Card")]).is_some());
    }
}
