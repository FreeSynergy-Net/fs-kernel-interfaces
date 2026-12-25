//! Rule 11d: a record row carries its kind.
//!
//! Pattern: Template Method (one rule of the fixed list). The kit does not know which kind a form's records have (a form
//! declaration names no record kind), so the rule asks what it can: every row names a kind that parses as a [`KindName`]. A
//! list of mixed kinds is legal (a search page, a collection, a contained-in view): the host reads the kind per row.

use super::cx::{Cx, Row};
use fs_kernel_interfaces::object::{CheckedName, KindName};

/// Does every row name a kind that is a [`KindName`]? A row with no kind, or with a word that is no kind name, fails.
fn every_row_names_a_kind(rows: &[Row]) -> bool {
    rows.iter().all(|row| KindName::parse(&row.kind).is_ok())
}

/// Every form that answers rows serves a kind on every row.
pub(crate) async fn kind_served(cx: &mut Cx<'_>) {
    for reach in cx.reaches() {
        let Ok(page) = cx.page_at(&reach, &[], 100).await else {
            continue;
        };
        if page.rows.is_empty() {
            continue;
        }
        cx.ensure(
            every_row_names_a_kind(&page.rows),
            &reach.row("11d a record row carries its kind"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{Row, every_row_names_a_kind};

    fn row(kind: &str) -> Row {
        Row {
            kind: kind.to_owned(),
            ..Row::default()
        }
    }

    #[test]
    fn a_row_with_no_kind_is_refused() {
        assert!(!every_row_names_a_kind(&[row("Card"), row("")]));
    }

    #[test]
    fn a_kind_that_is_no_kind_name_is_refused() {
        assert!(!every_row_names_a_kind(&[row("not a kind!")]));
    }

    #[test]
    fn rows_of_two_kinds_in_one_form_pass() {
        assert!(every_row_names_a_kind(&[row("Card"), row("Note")]));
    }

    #[test]
    fn rows_that_name_the_same_kind_pass() {
        assert!(every_row_names_a_kind(&[row("Card"), row("Card")]));
    }
}
