//! `RightsRules::sees`: a rule that hides nothing by record keeps its answers; a rule that overrides it hides.
//! Pattern: Conformance kit - one row per way of answering.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::decision::{Decide, Ruling};
use fs_kernel_interfaces::module::fake::OwnerOnly;
use fs_kernel_interfaces::module::{
    Actor, Allowed, Ask, Caller, Context, HiddenReason, RightsRules, Seen, Verdict,
};
use fs_kernel_interfaces::owner::fake::person;

fn context() -> Context {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    Context::from_connection(
        caller,
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    )
}

/// A rule that hides one record by name and decides like the owner-only fake otherwise.
struct Hides {
    record: &'static str,
    inner: OwnerOnly,
}

impl Decide<Ask<'_>> for Hides {
    type Yes = Allowed;
    type No = fs_kernel_interfaces::module::Denied;

    fn decide(&self, ask: &Ask<'_>) -> Verdict {
        match ask.record {
            Some(record) if self.sees(ask.who, record) == Seen::Hidden => Ruling::No(
                fs_kernel_interfaces::module::Denied::fixed("unknown-record"),
            ),
            _ => self.inner.decide(ask),
        }
    }
}

impl RightsRules for Hides {
    fn hidden(&self, who: &Context, record: &str, field: &str) -> Option<HiddenReason> {
        self.inner.hidden(who, record, field)
    }

    fn sees(&self, _: &Context, record: &str) -> Seen {
        if record == self.record {
            Seen::Hidden
        } else {
            Seen::Visible
        }
    }
}

#[test]
fn a_rule_that_does_not_override_sees_shows_every_record() {
    let rules = OwnerOnly::default();
    assert_eq!(rules.sees(&context(), "urn:uuid:any"), Seen::Visible);
    assert!(rules.sees(&context(), "urn:uuid:any").is_visible());
}

#[test]
fn a_rule_that_overrides_sees_hides_exactly_its_record() {
    let rules = Hides {
        record: "urn:uuid:secret",
        inner: OwnerOnly::default(),
    };
    assert_eq!(rules.sees(&context(), "urn:uuid:secret"), Seen::Hidden);
    assert_eq!(rules.sees(&context(), "urn:uuid:other"), Seen::Visible);
}

#[test]
fn what_decide_refuses_and_what_sees_hides_agree() {
    let rules = Hides {
        record: "urn:uuid:secret",
        inner: OwnerOnly::default(),
    };
    let who = context();
    let ask = Ask::new(
        &who,
        "group.update",
        Some("urn:uuid:secret"),
        fs_kernel_types::Utc::from_millis(0),
    );
    assert!(rules.decide(&ask).granted().is_none());
}

#[test]
fn a_decide_that_allows_a_named_record_implies_sees_visible() {
    let who = context();
    let rules = Hides {
        record: "urn:uuid:secret",
        inner: OwnerOnly::default().owning("urn:uuid:mine", who.person().clone()),
    };
    let ask = Ask::new(
        &who,
        "group.update",
        Some("urn:uuid:mine"),
        fs_kernel_types::Utc::from_millis(0),
    );
    assert!(rules.decide(&ask).granted().is_some());
    assert!(rules.sees(&who, "urn:uuid:mine").is_visible());
}
