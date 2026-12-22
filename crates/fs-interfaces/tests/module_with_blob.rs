//! `invokeWithBlob` (Rust side): a module that takes no bytes refuses `apply_with_blob` as `unsupported`, so a new method never breaks a module.
//! Pattern: Conformance row for the default of a new trait method. Needs feature `fake`.
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::fake::OwnerOnlyModule;
use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{
    Actor, Caller, Context, ModuleCore, PulledBlob, PulledSize, Refusal,
};
use fs_kernel_interfaces::object::{CheckedName as _, Command, CommandKey, KindName};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::Utc;

/// A source that must never be read: the default refuses before the first byte.
struct NeverRead;

impl PulledBlob for NeverRead {
    async fn size(&self) -> Result<PulledSize, Refusal> {
        panic!("the default refuses before it asks the size");
    }

    async fn read(&self, _: u64, _: u32) -> Result<Vec<u8>, Refusal> {
        panic!("the default refuses before the first read");
    }
}

#[test]
fn the_default_refuses_unsupported_before_any_read() {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let cx = Context::from_connection(
        caller,
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    );
    let key = CommandKey::parse("note.create").expect("a key");
    let command = Command::new(KindName::parse("Note").expect("a kind"), "Create", &key);
    let sent = command.stamped_by_connection(cx, Utc::from_millis(0));
    let module = OwnerOnlyModule::new();
    let got = futures::executor::block_on(module.apply_with_blob(&sent, &NeverRead));
    assert!(got.expect_err("refused").is(kinds::UNSUPPORTED));
}

#[test]
fn a_claimed_media_type_is_parsed_once_and_a_bad_claim_is_no_claim() {
    assert!(PulledSize::new(3, "image/png").claimed_media_type.is_some());
    assert!(
        PulledSize::new(3, "not a type")
            .claimed_media_type
            .is_none()
    );
    assert!(PulledSize::new(3, "").claimed_media_type.is_none());
}
