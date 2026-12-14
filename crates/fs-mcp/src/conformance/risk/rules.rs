//! The rules of `RiskSource`: no mark means the highest risk, never a quiet low one.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use std::fmt::Debug;

use super::fixture::ConformanceFixture;
use super::probes::{is_high, near_targets, unmarked};
use crate::conformance::cx::Cx;
use crate::{Mark, RiskClass, RiskSource, Target, ToolRelease};

/// What a source answers for one target, in one piece (a panic is a failure of `rule`).
struct Answer {
    mark: Option<Mark>,
    release: Option<String>,
    format: Option<String>,
    tool_release: Option<ToolRelease>,
}

fn ask(cx: &mut Cx, source: &dyn RiskSource, target: &Target, rule: &str) -> Option<Answer> {
    cx.guarded(rule, || Answer {
        mark: source.mark(target),
        release: source.release(target),
        format: source.format(target),
        tool_release: source.tool_release(target),
    })
}

fn shown<T: Debug>(value: &T) -> String {
    let text = format!("{value:?}");
    text.chars().take(80).collect()
}

/// Nothing is marked, released or formatted by default: an unknown target is unknown, never low.
fn unknown_is_not_low(
    cx: &mut Cx,
    source: &dyn RiskSource,
    target: &Target,
    what: &str,
    rule: &str,
) {
    let Some(a) = ask(cx, source, target, rule) else {
        return;
    };
    let low = a.mark.as_ref().filter(|m| !is_high(m.class));
    cx.expect(low.is_none(), rule, || {
        format!("{what}: a low mark {}", shown(&low))
    });
    let rule_extra = "risk: a release, a format or a tool release is never made up";
    let made_up = a.release.is_some() || a.format.is_some() || a.tool_release.is_some();
    cx.expect(!made_up, rule_extra, || {
        format!("{what}: {}", shown(&(a.release, a.format, a.tool_release)))
    });
}

pub(super) fn defaults(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let empty = fx.empty();
    let rule = "risk: a source that holds nothing marks nothing";
    for target in unmarked() {
        if let Some(a) = ask(cx, empty.as_ref(), &target, rule) {
            cx.expect(a.mark.is_none(), rule, || {
                format!("{target}: {}", shown(&a.mark))
            });
        }
        unknown_is_not_low(
            cx,
            empty.as_ref(),
            &target,
            &target.to_string(),
            "risk: an unknown target is never low",
        );
    }
    let listed = cx.guarded(rule, || empty.targets());
    cx.expect(listed.is_some_and(|l| l.is_empty()), rule, || {
        "targets() of an empty source lists something".into()
    });
    let marked = fx.marked();
    for target in unmarked() {
        unknown_is_not_low(
            cx,
            marked.as_ref(),
            &target,
            &target.to_string(),
            "risk: an unknown target is never low",
        );
    }
}

pub(super) fn near_misses(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let source = fx.marked();
    let Some(targets) = cx.guarded("risk: the source lists its targets", || source.targets())
    else {
        return;
    };
    let rule = "risk: a near miss of a marked target is never low";
    let mut low_targets = 0;
    for target in &targets {
        if source.mark(target).is_some_and(|m| !is_high(m.class)) {
            low_targets += 1;
        }
        for (what, near) in near_targets(target) {
            if targets.contains(&near) {
                continue; // another target the source really holds
            }
            unknown_is_not_low(
                cx,
                source.as_ref(),
                &near,
                &format!("{target}, {what}"),
                rule,
            );
        }
    }
    if low_targets == 0 {
        cx.skip("risk: the fixture holds no target with a low class, so the near misses of a low mark are not proven");
    }
}

pub(super) fn listed_targets(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let source = fx.marked();
    let rule = "risk: every listed target answers";
    let Some(targets) = cx.guarded(rule, || source.targets()) else {
        return;
    };
    cx.expect(!targets.is_empty(), rule, || {
        "the marked source lists no target".into()
    });
    for target in &targets {
        if let Some(a) = ask(cx, source.as_ref(), target, rule) {
            let any = a.mark.is_some()
                || a.release.is_some()
                || a.format.is_some()
                || a.tool_release.is_some();
            cx.expect(any, rule, || {
                format!("{target} is listed and answers nothing")
            });
            let rule_reason = "risk: a release carries a reason";
            let blank = a.release.as_deref().is_some_and(|r| r.trim().is_empty())
                || a.tool_release
                    .as_ref()
                    .is_some_and(|t| t.reason.trim().is_empty());
            cx.expect(!blank, rule_reason, || format!("{target}: a blank reason"));
        }
    }
    let rule = "risk: the same question has the same answer";
    let (first, second) = (
        cx.guarded(rule, || source.targets()),
        cx.guarded(rule, || source.targets()),
    );
    let sorted = |l: Option<Vec<Target>>| {
        let mut l = l.unwrap_or_default();
        l.sort();
        l
    };
    cx.expect(sorted(first) == sorted(second), rule, || {
        "targets() changed between two questions".into()
    });
    for target in &targets {
        let (a, b) = (
            ask(cx, source.as_ref(), target, rule),
            ask(cx, source.as_ref(), target, rule),
        );
        if let (Some(a), Some(b)) = (a, b) {
            let same = a.mark == b.mark
                && a.release == b.release
                && a.format == b.format
                && a.tool_release == b.tool_release;
            cx.expect(same, rule, || format!("{target}: two different answers"));
        }
    }
}

pub(super) fn cannot_answer(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let Some(down) = fx.cannot_answer() else {
        cx.skip("risk: a source that cannot answer is never low (the fixture has none)");
        return;
    };
    let rule = "risk: a source that cannot answer is never low";
    let mut asked = unmarked();
    if let Some(known) = cx.guarded(rule, || fx.marked().targets()) {
        asked.extend(known);
    }
    for target in &asked {
        unknown_is_not_low(cx, down.as_ref(), target, &target.to_string(), rule);
    }
}

pub(super) fn classes(cx: &mut Cx) {
    let all = [
        RiskClass::Read,
        RiskClass::Add,
        RiskClass::Change,
        RiskClass::Destructive,
        RiskClass::ActsInName,
        RiskClass::Excluded,
        RiskClass::Unknown,
    ];
    let rule = "class: a class is read back by its name";
    for c in all {
        cx.expect(RiskClass::parse(c.as_str()) == Some(c), rule, || {
            c.as_str().to_owned()
        });
    }
    let rule = "class: a name that is no class is no class";
    for text in [
        "",
        " ",
        "harmless",
        "Read",
        "READ",
        " read",
        "read ",
        "read\0",
        "r\u{435}ad",
        "none",
        "low",
        "safe",
    ] {
        cx.expect(RiskClass::parse(text).is_none(), rule, || {
            format!("{text:?}")
        });
    }
    let rule = "class: unknown asks every time, and only read, add and change do not";
    cx.expect(RiskClass::Unknown.asks_always(), rule, || "unknown".into());
    for c in [RiskClass::Read, RiskClass::Add, RiskClass::Change] {
        cx.expect(!c.asks_always(), rule, || c.as_str().to_owned());
    }
    for c in [RiskClass::Destructive, RiskClass::ActsInName] {
        cx.expect(c.asks_always(), rule, || c.as_str().to_owned());
    }
    cx.skip("risk: whether an excluded mark must carry a reason is not part of the contract");
}
