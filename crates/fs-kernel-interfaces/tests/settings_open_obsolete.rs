//! `SettingsHub.open` of `settings.capnp`: the 0.6 `program` slot stays but is never a scope.
//! Pattern: Specification of the wire rule "the stamp decides; a word in the old slot decides nothing".

use fs_kernel_interfaces::settings_capnp::settings_hub;

#[test]
fn the_old_program_slot_is_kept_and_is_only_text() {
    let mut msg = capnp::message::Builder::new_default();
    let mut params = msg.init_root::<settings_hub::open_params::Builder<'_>>();
    params.set_obsolete_program("other-program");
    let params = params.into_reader();
    assert_eq!(
        params.get_obsolete_program().unwrap().to_str().unwrap(),
        "other-program"
    );
}

#[test]
fn an_unfilled_slot_is_empty_text() {
    let mut msg = capnp::message::Builder::new_default();
    let params = msg
        .init_root::<settings_hub::open_params::Builder<'_>>()
        .into_reader();
    assert!(params.get_obsolete_program().unwrap().is_empty());
}
