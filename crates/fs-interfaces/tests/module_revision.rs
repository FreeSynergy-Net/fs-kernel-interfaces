//! `RecordView.revision`: the token a read serves, as the fake module serves it (needs feature `fake`).
#![cfg(feature = "fake")]

use fs_kernel_interfaces::module::fake::{CREATE, OwnerOnlyModule, SET};
use fs_kernel_interfaces::module::{
    Actor, Caller, Context, Invocation, ModuleCore, ModuleRead, PageQuery, RecordView,
    RevisionToken,
};
use fs_kernel_interfaces::object::{CheckedName, Command, CommandKey, KindName};
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::Utc;
use std::future::Future;
use std::pin::pin;
use std::task::{Context as TaskCx, Poll, Waker};

fn run<F: Future>(f: F) -> F::Output {
    let mut f = pin!(f);
    let mut task = TaskCx::from_waker(Waker::noop());
    match f.as_mut().poll(&mut task) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("the fake future must be ready at once"),
    }
}

#[test]
fn a_new_view_has_no_revision() {
    assert_eq!(RecordView::default().revision, None);
}

#[test]
fn the_fake_serves_a_revision_that_moves_with_each_write() {
    let module = OwnerOnlyModule::new();
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let alice = Context::from_connection(
        caller,
        Actor::Person,
        person("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01"),
    );
    let at = Utc::from_millis(0);
    let write = |command: &str, kind: &str, record: Option<&str>| {
        let mut c = Command::new(
            KindName::parse("Note").expect("a kind name"),
            kind,
            &CommandKey::parse(command).expect("a command key"),
        )
        .arg("text", "hello");
        if let Some(r) = record {
            c = c.on(r);
        }
        run(module.apply(&c.stamped_by_connection(alice.clone(), at))).expect("write");
    };
    write(CREATE, "Create", None);
    let revision = || {
        run(module.page(&alice, PageQuery::default()))
            .expect("page")
            .records[0]
            .revision
            .clone()
    };
    assert_eq!(revision(), RevisionToken::from_wire_text("1"));
    write(SET, "Update", Some("note-1"));
    assert_eq!(revision(), RevisionToken::from_wire_text("2"));
}

/// The wire field `revision` is appended: empty text is "none", a text is the token, and an old writer's record reads as none.
#[test]
fn the_wire_field_is_empty_for_none_and_carries_the_token() {
    use fs_kernel_interfaces::formsource_capnp::record_view;
    fn wire(of: &RecordView) -> String {
        let mut msg = capnp::message::Builder::new_default();
        let mut w = msg.init_root::<record_view::Builder<'_>>();
        w.set_id(&of.id);
        if let Some(t) = &of.revision {
            w.set_revision(t.wire());
        }
        w.into_reader().get_revision().unwrap().to_string().unwrap()
    }
    let mut view = RecordView::default();
    assert_eq!(wire(&view), "");
    view.revision = RevisionToken::from_wire_text("42");
    assert_eq!(wire(&view), "42");
}

#[test]
fn an_invocation_hands_out_its_expect_as_the_token_a_read_serves() {
    let mut write = Invocation::default();
    assert_eq!(write.expected_revision(), None);
    write.expect = RevisionToken::from_wire_text("7");
    assert_eq!(
        write.expected_revision(),
        RevisionToken::from_wire_text("7")
    );
    // The wire rule: empty text is none.
    write.expect = RevisionToken::from_wire_text("");
    assert_eq!(write.expected_revision(), None);
}
