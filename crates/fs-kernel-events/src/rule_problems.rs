//! Why a recurrence rule cannot be expanded by [`crate::recur`].
//!
//! Pattern: Specification (the rule judges itself); an extension trait because `RecurrenceRule` lives in
//! `fs-jscalendar` and an inherent `impl` would break the orphan rule.

use crate::draft::{Frequency, Problem, RecurrenceRule, Skip};

/// Pattern: Specification - what this fake can expand, asked of the rule itself.
pub trait RuleProblems {
    /// Reasons why the fake cannot expand this rule (empty = fine).
    #[must_use]
    fn problems(&self) -> Vec<Problem>;
}

impl RuleProblems for RecurrenceRule {
    fn problems(&self) -> Vec<Problem> {
        let mut out = Vec::new();
        let mut no = |field: &str, reason: &str| {
            out.push(Problem {
                field: format!("recurrence.{field}"),
                reason: reason.to_owned(),
            });
        };
        if matches!(
            self.frequency,
            Frequency::Hourly | Frequency::Minutely | Frequency::Secondly
        ) {
            no(
                "frequency",
                "the fake expands daily, weekly, monthly and yearly rules only",
            );
        }
        if self.interval == 0 {
            no("interval", "must be at least 1");
        }
        if self
            .rscale
            .as_deref()
            .is_some_and(|r| !r.eq_ignore_ascii_case("gregorian"))
        {
            no("rscale", "only the gregorian calendar");
        }
        if !(self.by_year_day.is_empty()
            && self.by_week_no.is_empty()
            && self.by_hour.is_empty()
            && self.by_minute.is_empty()
            && self.by_second.is_empty())
        {
            no(
                "by",
                "by_year_day, by_week_no, by_hour, by_minute, by_second are not expanded",
            );
        }
        if self.by_month.iter().any(|m| m.leap) {
            no("by_month", "leap months need another calendar");
        }
        if self.skip != Skip::Omit {
            no("skip", "only `omit`");
        }
        out
    }
}
