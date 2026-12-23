//! `Store.programRules` of `settings.capnp`: what is left unset is never "allowed" and never "no rules".
//! Pattern: Specification of the wire rule "ordinal 0 is the strict answer".

use fs_kernel_interfaces::settings_capnp::{ProgramRule, program_rule_entry, program_rules};

#[test]
fn an_unfilled_answer_is_unknown_not_an_empty_list() {
    let mut msg = capnp::message::Builder::new_default();
    let answer = msg.init_root::<program_rules::Builder<'_>>().into_reader();
    assert!(matches!(answer.which(), Ok(program_rules::Unknown(_))));
}

#[test]
fn an_empty_list_is_known() {
    let mut msg = capnp::message::Builder::new_default();
    let mut answer = msg.init_root::<program_rules::Builder<'_>>();
    answer.reborrow().init_known(0);
    let answer = answer.into_reader();
    assert!(matches!(answer.which(), Ok(program_rules::Known(Ok(l))) if l.is_empty()));
}

#[test]
fn an_entry_without_a_rule_is_global_only() {
    let mut msg = capnp::message::Builder::new_default();
    let entry = msg
        .init_root::<program_rule_entry::Builder<'_>>()
        .into_reader();
    assert_eq!(entry.get_rule(), Ok(ProgramRule::GlobalOnly));
}
