//! The two traits: object-safe with a borrowed input, and every `Decide` is a `DecideAsync`.

mod common;

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use common::Denied;
use fs_kernel_decision::{Decide, DecideAsync, Ruling};

/// A borrowed input, like the `Ask` of the rights rules.
struct Ask<'a> {
    who: &'a str,
}

struct OnlyAnn;

impl<'a> Decide<Ask<'a>> for OnlyAnn {
    type Yes = ();
    type No = Denied;

    fn decide(&self, ask: &Ask<'a>) -> Ruling<(), Denied> {
        if ask.who == "ann" {
            Ruling::Yes(())
        } else {
            Ruling::No(Denied("not-owner"))
        }
    }
}

fn ready<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("a synchronous rule is ready at once"),
    }
}

#[test]
fn a_rule_is_usable_behind_dyn_with_a_borrowed_input() {
    let name = String::from("ann");
    let rule: &dyn Decide<Ask<'_>, Yes = (), No = Denied> = &OnlyAnn;
    assert_eq!(rule.decide(&Ask { who: &name }), Ruling::Yes(()));
}

#[test]
fn every_decide_is_a_decide_async_with_the_same_ruling() {
    let ask = Ask { who: "bob" };
    let direct = OnlyAnn.decide(&ask);
    assert_eq!(ready(OnlyAnn.decide_async(&ask)), direct);
    let behind: Box<dyn Decide<Ask<'_>, Yes = (), No = Denied>> = Box::new(OnlyAnn);
    assert_eq!(ready(behind.decide_async(&ask)), direct);
    let as_async: &dyn DecideAsync<Ask<'_>, Yes = (), No = Denied> = &OnlyAnn;
    assert_eq!(ready(as_async.decide_async(&ask)), direct);
}
