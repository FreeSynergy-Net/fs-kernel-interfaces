//! A change of kind: what is refused, that every reason is kept, and what a yes carries.

mod common;

use common::{Actor, actor, directory, kind};
use fs_kernel_actor_kinds::{
    ActorKindKey, KindChange, KindRefused, KindRulings, Missing, StateHeld, StateKey, TrackKey,
};
use fs_kernel_decision::{Reasons, Ruling, Why};
use fs_kernel_registry::Keyed;
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{BasicValue, Date};

fn reasons(ruling: Ruling<KindChange, Reasons<Missing>>) -> Vec<(String, String)> {
    let Ruling::No(lacking) = ruling else {
        panic!("not a no: {ruling:?}");
    };
    lacking
        .iter()
        .map(|m| {
            let about = m.ability().map(ToString::to_string);
            let about = about.or_else(|| m.kind().map(ToString::to_string));
            (m.code().to_string(), about.unwrap_or_default())
        })
        .collect()
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect()
}

#[test]
fn an_ai_never_becomes_a_human() {
    let directory = directory();
    let ruling = directory.change(&actor("core.ai"), &kind("core.human"));
    assert_eq!(
        reasons(ruling),
        pairs(&[("fixed-ability", "is-ai"), ("fixed-ability", "is-human")])
    );
}

#[test]
fn every_reason_is_kept() {
    let directory = directory();
    let ruling = directory.change(&actor("core.ai"), &kind("xx.strict"));
    assert_eq!(
        reasons(ruling),
        pairs(&[
            ("other-home", "xx.strict"),
            ("fixed-ability", "is-ai"),
            ("fixed-ability", "is-human"),
            ("ability-unknown", "nobody-knows"),
            ("lack.one", ""),
            ("lack.two", ""),
        ])
    );
}

#[test]
fn only_the_same_home_and_only_known_kinds() {
    let directory = directory();
    assert_eq!(
        reasons(directory.change(&actor("xx.old"), &kind("core.group"))),
        pairs(&[("other-home", "core.group")])
    );
    assert_eq!(
        reasons(directory.change(&actor("core.actor"), &ActorKindKey::top())),
        pairs(&[("other-home", "core.actor")])
    );
    assert_eq!(
        reasons(directory.change(&actor("yy.gone"), &kind("yy.never"))),
        pairs(&[("kind-unknown", "yy.gone"), ("kind-unknown", "yy.never")])
    );
}

#[test]
fn a_yes_carries_the_warnings_and_the_states_that_end() {
    let directory = directory();
    let held = StateHeld::new(
        TrackKey::parse("registration").expect("sample key"),
        StateKey::parse("registered").expect("sample key"),
        Date::parse("2026-12-08").expect("sample date"),
        semver::Version::new(1, 0, 0),
    );
    let old = Actor(kind("xx.old"), vec![held.clone()]);
    let Ruling::Yes(change) = directory.change(&old, &kind("xx.new")) else {
        panic!("refused");
    };
    let said: Vec<String> = change
        .warnings()
        .iter()
        .map(|c| c.text().to_string())
        .collect();
    assert_eq!(said, ["warn.leave", "warn.enter"]);
    assert_eq!(change.ending(), [held]);
}

#[test]
fn a_silent_rule_is_no_yes() {
    let directory = directory();
    let ruling = directory.change(&actor("xx.old"), &kind("xx.quiet"));
    assert_eq!(ruling, Ruling::Nothing);
}

#[test]
fn a_no_is_a_reason_of_the_standard() {
    let lacking = Reasons::one(Missing::named(Missing::OTHER_HOME));
    assert_eq!(lacking.code(), Missing::OTHER_HOME);
    assert_eq!(lacking.kind().key(), KindRefused.key());
    assert_eq!(lacking.kind().status().code(), 409);
}
