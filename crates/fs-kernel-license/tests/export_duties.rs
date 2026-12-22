//! A passed-on override that travels through `proposed_export` keeps the duties of the license on the later `may`.

mod common;

use common::{around, claim, duty, operand, person, six, term, with};
use fs_kernel_decision::Ruling;
use fs_kernel_license::{License, LicenseName, Override, Permission, Policy, Reach, Rule, Until};
use fs_kernel_types::Utc;

#[test]
fn passed_on_override_keeps_attribution_through_proposed_export() {
    // The source permits distribute only until 1000 ms and asks for attribution; the override widens it for the actor.
    let until = Until::new(operand("odrl:dateTime"), Utc::from_millis(1000));
    let row = Policy::nothing().permit(
        Permission::of(Rule::on(term("odrl:distribute")).when(until))
            .with_duty(duty("odrl:attribute")),
    );
    let table = with(six(), "LicenseRef-dated", row);
    let source = License::named(
        LicenseName::parse("LicenseRef-dated").expect("a license"),
        claim(),
        &table,
    )
    .with_override(Override::new(
        claim(),
        person("actor"),
        vec![term("odrl:distribute")],
        Reach::PassedOn,
    ));
    let Ruling::Yes(joined) = License::proposed_export(&[source]) else {
        panic!("one source must give a proposal");
    };
    // Later than the date: only the override carries the yes, and it must still carry the duty.
    let late = around().at(Utc::from_millis(5000));
    match joined.may(&term("odrl:distribute"), &late) {
        Ruling::Yes(granted) => assert_eq!(
            granted.duties(),
            &[duty("odrl:attribute")],
            "wrong yes: the attribution duty is gone"
        ),
        other => panic!("the passed-on override must give a yes, got {other:?}"),
    }
}
