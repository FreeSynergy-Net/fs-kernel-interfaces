//! The row-level rule of the pinned channels of `rows@1.2.0`: `pinned-order` and `pinned-label` mean something only on a row that IS pinned.
//!
//! Pattern: Specification - one small predicate over the values of one row; rule 22 asks it for every row of a form that declares a `pinned-label` field.

use fs_kernel_interfaces::forms::{PINNED_CHANNEL, PINNED_LABEL_CHANNEL, PINNED_ORDER_CHANNEL};

/// The pinned channels a row carries although `pinned` is not true at it (a value `true`, as the flag is written). Empty = the row is fine.
pub(crate) fn unpinned_with_pinned_channels(values: &[(String, String)]) -> Vec<&'static str> {
    let pinned = values
        .iter()
        .any(|(path, text)| path == PINNED_CHANNEL && text == "true");
    if pinned {
        return Vec::new();
    }
    [PINNED_ORDER_CHANNEL, PINNED_LABEL_CHANNEL]
        .into_iter()
        .filter(|name| values.iter().any(|(path, _)| path == name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::unpinned_with_pinned_channels;

    fn row(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(p, t)| ((*p).to_owned(), (*t).to_owned()))
            .collect()
    }

    #[test]
    fn a_pinned_row_may_carry_order_and_label() {
        let r = row(&[
            ("pinned", "true"),
            ("pinned-order", "1"),
            ("pinned-label", "mycard.you"),
        ]);
        assert_eq!(unpinned_with_pinned_channels(&r), Vec::<&str>::new());
        assert_eq!(
            unpinned_with_pinned_channels(&row(&[("description", "x")])),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn order_or_label_without_pinned_true_is_refused() {
        let no_flag = row(&[("pinned-order", "1"), ("pinned-label", "mycard.you")]);
        assert_eq!(
            unpinned_with_pinned_channels(&no_flag),
            ["pinned-order", "pinned-label"]
        );
        let false_flag = row(&[("pinned", "false"), ("pinned-label", "mycard.you")]);
        assert_eq!(unpinned_with_pinned_channels(&false_flag), ["pinned-label"]);
    }
}
