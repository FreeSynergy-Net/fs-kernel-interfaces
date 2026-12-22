//! Rules that answer what they are told and count how often they are asked, and a driver that asks both kinds.

use std::fmt::Debug;
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use fs_kernel_decision::{Decide, DecideAsync, Deciding, NeedKey, Needed, Pending, Ruling};
use fs_kernel_types::contract_name::CheckedName;

use super::Denied;

pub type R = Ruling<u8, Denied>;

pub fn waits(word: &str) -> Pending {
    Pending::missing(Needed::of(NeedKey::parse(word).expect("a key")))
}

/// One of each answer.
pub fn four() -> [R; 4] {
    [
        Ruling::Yes(1),
        Ruling::No(Denied("no-rule")),
        Ruling::Nothing,
        Ruling::NotYet(waits("a")),
    ]
}

/// Answers `.0`, and counts in `.1`.
pub struct Says<'c>(pub R, pub &'c AtomicUsize);

impl Decide<()> for Says<'_> {
    type Yes = u8;
    type No = Denied;

    fn decide(&self, (): &()) -> R {
        self.1.fetch_add(1, Ordering::Relaxed);
        self.0.clone()
    }
}

impl DecideAsync<()> for Says<'_> {
    type Yes = u8;
    type No = Denied;

    fn decide_async<'a>(&'a self, given: &'a ()) -> Deciding<'a, u8, Denied> {
        Box::pin(std::future::ready(self.decide(given)))
    }
}

/// The ruling of `rule`, asked both ways; they must agree, and so must the number of parts asked.
pub fn both_ways<D, Y, N>(rule: &D, asked: &AtomicUsize) -> (Ruling<Y, N>, usize)
where
    D: Decide<(), Yes = Y, No = N> + DecideAsync<(), Yes = Y, No = N>,
    Y: PartialEq + Debug,
    N: PartialEq + Debug,
{
    asked.store(0, Ordering::Relaxed);
    let direct = Decide::decide(rule, &());
    let count = asked.swap(0, Ordering::Relaxed);
    let later = match pin!(rule.decide_async(&())).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(ruling) => ruling,
        Poll::Pending => panic!("these parts are ready at once"),
    };
    assert_eq!(later, direct);
    assert_eq!(asked.load(Ordering::Relaxed), count);
    (direct, count)
}
