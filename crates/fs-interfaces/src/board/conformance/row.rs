//! How a row of these kits is written: a check function, turned into one rule object.
//!
//! Pattern: Adapter - a check function behind `fs_conformance::Rule`.

use fs_conformance::{Cx, Need, Verdict};
use fs_types::coded::{Coded, ErrorCode};

/// A row did not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum KitCode {
    Broken,
}

impl ErrorCode for KitCode {
    const PREFIX: &'static str = "board-error-";
    const ALL: &'static [Self] = &[Self::Broken];

    fn as_str(self) -> &'static str {
        "broken"
    }
}

/// Why a row did not pass.
pub(super) enum Not {
    /// The behaviour is wrong; the words are for the developer.
    Broke(&'static str),
    /// The case does not offer what the row needs.
    Missing(Need),
    /// The row is about another sort of source; listed as skipped, never as passed.
    OtherSort(Need),
}

pub(super) type Checked = Result<(), Not>;

pub(super) fn hold(holds: bool, what: &'static str) -> Checked {
    holds.then_some(()).ok_or(Not::Broke(what))
}

pub(super) fn verdict(checked: Checked, cx: &Cx) -> Verdict {
    match checked {
        Ok(()) => Verdict::Pass,
        Err(Not::Broke(what)) => {
            Verdict::Fail(Coded::new(KitCode::Broken).with_text("what", what).erase())
        }
        Err(Not::Missing(need)) => cx.missing(need),
        Err(Not::OtherSort(need)) => Verdict::Skipped(need),
    }
}

macro_rules! row {
    ($name:ident, $fixture:ident, $id:ident, $check:ident) => {
        struct $name;

        #[async_trait::async_trait(?Send)]
        impl<F: $fixture> fs_conformance::Rule<F> for $name {
            fn id(&self) -> fs_conformance::RuleId {
                $id
            }

            async fn check(
                &self,
                fixture: &mut F,
                cx: &fs_conformance::Cx,
            ) -> fs_conformance::Verdict {
                super::row::verdict($check(fixture).await, cx)
            }
        }
    };
}
pub(super) use row;
