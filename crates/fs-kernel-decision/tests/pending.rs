//! Why not yet: never empty, the earliest time, everything missing once.

use fs_kernel_decision::{NeedKey, Needed, Pending};
use fs_kernel_types::Utc;
use fs_kernel_types::contract_name::{CheckedName, KindName};

fn need(word: &str) -> Needed {
    Needed::of(NeedKey::parse(word).expect("a key"))
}

fn at(ms: i64) -> Utc {
    Utc::from_millis(ms)
}

#[test]
fn each_way_to_build_one_names_something_to_wake_on() {
    assert_eq!(Pending::until(at(5)).wake(), (Some(at(5)), &[][..]));
    let one = Pending::missing(need("holder.confirm"));
    assert_eq!(one.wake(), (None, &[need("holder.confirm")][..]));
}

#[test]
fn two_times_give_the_earliest_in_either_order() {
    let (early, late) = (Pending::until(at(1)), Pending::until(at(9)));
    assert_eq!(early.clone().and(late.clone()).wake().0, Some(at(1)));
    assert_eq!(late.and(early).wake().0, Some(at(1)));
}

#[test]
fn a_time_and_a_missing_thing_are_both_kept() {
    let time = Pending::until(at(3));
    let thing = Pending::missing(need("ballots.closed"));
    let both = (Some(at(3)), &[need("ballots.closed")][..]);
    assert_eq!(time.clone().and(thing.clone()).wake(), both);
    assert_eq!(thing.and(time).wake(), both);
}

#[test]
fn missing_things_are_a_union_and_the_order_does_not_count() {
    let a = Pending::missing(need("b")).and(Pending::missing(need("a")));
    let b = Pending::missing(need("a")).and(Pending::missing(need("b")));
    assert_eq!(a, b);
    assert_eq!(a.clone().and(b).wake().1, &[need("a"), need("b")][..]);
}

#[test]
fn unreadable_is_a_thing_of_its_own() {
    let key = Needed::unreadable().key().cloned();
    assert_eq!(key, Some(NeedKey::fixed("unreadable")));
}

fn change(kind: &str) -> Needed {
    Needed::change_of(KindName::parse(kind).expect("a kind"))
}

#[test]
fn a_thing_is_named_by_a_word_or_by_a_kind() {
    let kind = change("Membership");
    assert_eq!(kind.kind().map(CheckedName::as_str), Some("Membership"));
    assert_eq!(kind.key(), None);
    let word = need("holder.confirm");
    assert_eq!(word.key().map(CheckedName::as_str), Some("holder.confirm"));
    assert_eq!(word.kind(), None);
}

#[test]
fn a_kind_never_equals_a_word_or_another_spelling() {
    assert_ne!(change("membership"), need("membership"));
    assert_ne!(change("membership"), change("Membership"));
    let both = Pending::missing(change("Task")).and(Pending::missing(need("task")));
    assert_eq!(both.clone().and(both.clone()), both);
    assert_eq!(both.wake().1.len(), 2);
}
