//! How a row of these kits is written: a check function, turned into one rule object.
//!
//! Pattern: Adapter - a check function behind `fs_conformance::Rule`.

use fs_conformance::Verdict;
use fs_types::coded::{Coded, ErrorCode};

/// A row did not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum KitCode {
    Broken,
}

impl ErrorCode for KitCode {
    const PREFIX: &'static str = "signing-error-";
    const ALL: &'static [Self] = &[Self::Broken];

    fn as_str(self) -> &'static str {
        "broken"
    }
}

/// What was wrong; the words are for the developer.
pub(super) type Checked = Result<(), &'static str>;

pub(super) fn hold(holds: bool, what: &'static str) -> Checked {
    holds.then_some(()).ok_or(what)
}

pub(super) fn verdict(checked: Checked) -> Verdict {
    match checked {
        Ok(()) => Verdict::Pass,
        Err(what) => Verdict::Fail(Coded::new(KitCode::Broken).with_text("what", what).erase()),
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
                _: &fs_conformance::Cx,
            ) -> fs_conformance::Verdict {
                super::row::verdict($check(fixture))
            }
        }
    };
}
pub(super) use row;
