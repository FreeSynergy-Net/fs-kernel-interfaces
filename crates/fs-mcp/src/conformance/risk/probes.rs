//! The questions the rules ask: targets nobody marked and the near misses of the marked ones.
//!
//! Pattern: Test data.

use crate::conformance::near::near_misses;
use crate::{RiskClass, Target};

/// Targets no source of the rules holds.
pub(super) fn unmarked() -> Vec<Target> {
    vec![
        Target::item("zzconf", "Nothing", "nothing"),
        Target::owner("zzconf", "Nothing"),
        Target::item("zzconf", "Nothing", "nothing.param"),
        Target::item("", "", ""),
        Target::item("zzconf", "", "x"),
    ]
}

/// Whether a class is at the top of the scale: it asks every time or the target is out. Never a quiet "low".
pub(super) fn is_high(class: RiskClass) -> bool {
    class.asks_always() || class == RiskClass::Excluded
}

/// `file/Owner.name`, `file/Owner` or `file/Owner.method.param` taken apart again.
fn parts(target: &Target) -> Option<(String, String, Option<String>)> {
    let (file, rest) = target.as_str().split_once('/')?;
    Some(match rest.split_once('.') {
        Some((owner, name)) => (file.to_owned(), owner.to_owned(), Some(name.to_owned())),
        None => (file.to_owned(), rest.to_owned(), None),
    })
}

fn build(file: &str, owner: &str, name: Option<&str>) -> Target {
    name.map_or_else(
        || Target::owner(file, owner),
        |n| Target::item(file, owner, n),
    )
}

/// Targets that differ from `target` in one part by one trick (case, a prefix, a trailing dot, a lookalike ...).
pub(super) fn near_targets(target: &Target) -> Vec<(String, Target)> {
    let Some((file, owner, name)) = parts(target) else {
        return Vec::new();
    };
    let mut all = Vec::new();
    for (what, f) in near_misses(&file) {
        all.push((format!("file, {what}"), build(&f, &owner, name.as_deref())));
    }
    for (what, o) in near_misses(&owner) {
        all.push((format!("owner, {what}"), build(&file, &o, name.as_deref())));
    }
    if let Some(n) = &name {
        for (what, m) in near_misses(n) {
            all.push((format!("name, {what}"), build(&file, &owner, Some(&m))));
        }
    }
    all.retain(|(_, t)| t != target);
    all
}
