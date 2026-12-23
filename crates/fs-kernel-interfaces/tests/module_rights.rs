//! Stufe 4, part 1: the fake module "only the owner may change" under the rules of the contract (needs feature `fake`).
#![cfg(feature = "fake")]

use fs_kernel_interfaces::object::Keyed as _;

use fs_kernel_interfaces::module::fake::{CREATE, KIND, OwnerOnlyModule, SET};
use fs_kernel_interfaces::object::CheckedName;
use fs_kernel_interfaces::object::CommandKey;
use std::future::Future;
use std::pin::pin;
use std::task::{Context as TaskCx, Poll, Waker};

use fs_kernel_interfaces::decision::Ruling;
use fs_kernel_interfaces::module::Allowed;
use fs_kernel_interfaces::module::{
    Actor, Ask, Caller, ChangeKind, ChangeRef, Claimed, Conflict, Context, Denied, FieldClash,
    HiddenField, HiddenReason, ModuleCore, ModuleRead, Refusal, StepRef, admit_revert,
};
use fs_kernel_interfaces::object::Command;
use fs_kernel_interfaces::owner::fake::person;
use fs_kernel_types::{BasicValue as _, ChangeOrigin, Reference, Utc};

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

fn cx(who: &str) -> Context {
    let caller = Caller::Connection(fs_kernel_os::link::Caller::made_up("1000", None));
    Context::from_connection(caller, Actor::Person, person(who))
}

#[test]
fn create_is_free_unknown_record_denied() {
    let module = OwnerOnlyModule::new();
    let alice = cx("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01");
    let bob = cx("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e02");
    let at = Utc::from_millis(0);
    assert_eq!(
        module.rules().decide(&Ask::new(&bob, CREATE, None, at)),
        Ruling::Yes(Allowed::new())
    );
    // Unknown record: denied for everybody.
    assert_eq!(
        module
            .rules()
            .decide(&Ask::new(&alice, SET, Some("note-1"), at)),
        Ruling::No(Denied::fixed("unknown-record"))
    );
}

/// Polls a future that never waits (the fake has nothing to await).
fn run<F: Future>(f: F) -> F::Output {
    let mut f = pin!(f);
    let mut task = TaskCx::from_waker(Waker::noop());
    match f.as_mut().poll(&mut task) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("the fake future must be ready at once"),
    }
}

#[test]
fn non_owner_is_denied_owner_is_allowed() {
    let module = OwnerOnlyModule::new();
    let alice = cx("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01");
    let bob = cx("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e02");
    let at = Utc::from_millis(0);
    // The test stands where the wrapper stands: it stamps the declared command with the context of the connection.
    let facts = module.declared().get(CREATE).expect("declared");
    assert_eq!(
        (facts.kind.as_str(), facts.activity.as_str()),
        (KIND, "Create")
    );
    let sent = Command::new(facts.kind.clone(), &facts.activity, &ck(CREATE))
        .arg("text", "hello")
        .stamped_by_connection(alice.clone(), at);
    let applied = run(module.apply(&sent)).expect("create");
    assert_eq!(applied.record, "note-1");
    assert_eq!(module.applied(), 1);
    let gone = run(admit_revert(&module, &alice, "a-1")).expect_err("the fake keeps no log");
    assert_eq!(gone.kind().key(), "unknown-change");
    assert_eq!(
        module
            .rules()
            .decide(&Ask::new(&bob, SET, Some("note-1"), at)),
        Ruling::No(Denied::fixed("not-owner"))
    );
    assert_eq!(
        module
            .rules()
            .decide(&Ask::new(&alice, SET, Some("note-1"), at)),
        Ruling::Yes(Allowed::new())
    );
    assert_eq!(module.rules().hidden(&bob, "note-1", "text"), None);
}

#[test]
fn constructors_build_the_values_from_outside() {
    let origin = ChangeOrigin::new(
        Some(Reference::parse("urn:uuid:1").expect("a person")),
        "settings",
        "w1",
        "",
    )
    .expect("an origin");
    let at = Utc::from_millis(5);
    let c = ChangeRef::new(
        "a-1",
        "note-1",
        "2",
        "1",
        origin.clone(),
        ChangeKind::Update,
        at,
    );
    assert_eq!((c.undoes.as_deref(), c.kind), (None, ChangeKind::Update));
    let u = ChangeRef::new("a-2", "note-1", "3", "2", origin, ChangeKind::Undo, at).undoing("a-1");
    assert_eq!(u.undoes.as_deref(), Some("a-1"));
    assert_eq!(ChangeKind::Undo.as_str(), "Undo");
    let clash = FieldClash::new("text", "now", "mine");
    let r = Refusal::conflict("note-1", Conflict::new(c, vec![clash]));
    assert_eq!((r.kind().key(), r.status().code()), ("conflict", 409));
    assert_eq!(r.clash().cloned().expect("typed").fields[0].mine, "mine");
    let h = HiddenField::new("secret", HiddenReason::NoRight);
    assert_eq!(h.path, "secret");
    assert_eq!(StepRef::new("run", "s1").step, "s1");
}

#[test]
fn introduce_changes_only_claimed() {
    let a = cx("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01");
    let b = a.clone().with_claimed(Claimed::new("settings", "w1", ""));
    assert_eq!(a.person(), b.person());
    assert_eq!((b.actor(), b.caller()), (a.actor(), a.caller()));
    assert_eq!(b.run(), None);
    assert_eq!(b.claimed().program, "settings");
    assert_eq!(a.claimed(), &Claimed::default());
}

#[test]
fn the_as2_word_is_read_once_and_only_create_has_no_before() {
    use ChangeKind::{Create, Delete, Undo, Update};
    for kind in [Create, Update, Delete, Undo] {
        assert_eq!(ChangeKind::of_as2(kind.as_str()), kind);
        assert_eq!(kind.has_before(), kind != Create);
    }
    for word in ["Add", "Move", "create", ""] {
        assert_eq!(ChangeKind::of_as2(word), Update, "{word}");
    }
}
