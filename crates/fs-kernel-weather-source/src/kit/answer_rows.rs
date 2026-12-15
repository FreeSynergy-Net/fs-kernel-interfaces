//! The rows about what a good answer looks like: W2 to W6.
//!
//! Pattern: Strategy - one object per row behind `fs_kernel_types_conformance::Rule`.

use async_trait::async_trait;
use fs_kernel_types::coded::Coded;
use fs_kernel_types_conformance::{Cx, Rule, RuleId, Verdict};

use super::{Fixture, KitCode};
use crate::{Forecast, Refused};

/// W2: the forecast names the source that gave it.
pub const NAMED: RuleId = RuleId::new("weather-source.named");
/// W3: the forecast is about the cell asked.
pub const CELL_ECHO: RuleId = RuleId::new("weather-source.cell-echo");
/// W4: every reading is a listed quantity in its one unit.
pub const UNITS: RuleId = RuleId::new("weather-source.units");
/// W5: every sample lies in the asked window.
pub const IN_WINDOW: RuleId = RuleId::new("weather-source.in-window");
/// W6: a forecast is good after it is issued.
pub const FRESH: RuleId = RuleId::new("weather-source.fresh");

pub(super) fn fail(code: KitCode) -> Verdict {
    Verdict::Fail(Coded::new(code).erase())
}

/// Ask the fixture's source the fixture's ask.
pub(super) async fn asked<F: Fixture>(fixture: &F) -> Result<Forecast, Refused> {
    fixture
        .source()
        .forecast(fixture.covered_cell(), fixture.answered_window())
        .await
}

/// A row that checks one property of the answer to the fixture's ask.
macro_rules! answer_row {
    ($row:ident, $id:ident, $code:expr, |$f:ident, $fixture:ident| $holds:expr) => {
        pub(super) struct $row;

        #[async_trait(?Send)]
        impl<F: Fixture> Rule<F> for $row {
            fn id(&self) -> RuleId {
                $id
            }

            async fn check(&self, $fixture: &mut F, _: &Cx) -> Verdict {
                let Ok($f) = asked($fixture).await else {
                    return fail(KitCode::AnswerRefused);
                };
                if $holds { Verdict::Pass } else { fail($code) }
            }
        }
    };
}

answer_row!(Named, NAMED, KitCode::WrongSource, |f, fixture| f.source()
    == fixture.source().name());
answer_row!(CellEcho, CELL_ECHO, KitCode::WrongCell, |f, fixture| f
    .cell()
    == fixture.covered_cell());
answer_row!(Units, UNITS, KitCode::UnitOrQuantity, |f, fixture| f
    .samples()
    .iter()
    .flat_map(crate::Sample::readings)
    .all(|r| fixture.source().vocabulary().admits(r)));
answer_row!(InWindow, IN_WINDOW, KitCode::OutsideWindow, |f, fixture| f
    .samples()
    .iter()
    .all(|s| fixture.answered_window().contains(s.at())));
answer_row!(Fresh, FRESH, KitCode::StaleOnArrival, |f, fixture| {
    let _ = &fixture;
    f.expires() > f.issued()
});
