//! The two traits: object-safe with a borrowed input; `Ready` makes a `Decide` a `DecideAsync`.

mod common;

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use common::Denied;
use fs_kernel_decision::{Decide, DecideAsync, Ready, Ruling};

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
fn ready_gives_the_ruling_of_the_rule_in_both_kinds() {
    for who in ["ann", "bob"] {
        let ask = Ask { who };
        let direct = OnlyAnn.decide(&ask);
        assert_eq!(Ready(OnlyAnn).decide(&ask), direct);
        assert_eq!(ready(Ready(OnlyAnn).decide_async(&ask)), direct);
        let as_async: Box<dyn DecideAsync<Ask<'_>, Yes = (), No = Denied>> =
            Box::new(Ready(OnlyAnn));
        assert_eq!(ready(as_async.decide_async(&ask)), direct);
    }
}
