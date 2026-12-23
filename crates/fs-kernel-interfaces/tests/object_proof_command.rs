//! `object::proof`, the conditions of its review: a proof belongs to ONE parameter of a command and is never written
//! down; the router believes a redeem only when the answer is exactly the sight that was expected.

use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{CheckedName, KindName, ObjectRef};
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_kernel_interfaces::module::{Actor, Applied, Page, PageQuery};
use fs_kernel_interfaces::object::{
    Command, Dispatch, Keyed, Link, NOT_SHOWN, Node, PROOFS_MAX, Proof, Redeem, Reply, Router,
    Sight, TreeAsk,
};
use fs_kernel_interfaces::owner::fake::sample;

fn ck(text: &str) -> CommandKey {
    CommandKey::parse(text).expect("a command key")
}

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

fn now<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("a test future waited"),
    }
}

#[test]
fn a_proof_belongs_to_one_parameter_and_is_never_guessed() {
    let (a, b) = (Proof::new("aaa").unwrap(), Proof::new("bbb").unwrap());
    let command = Command::new(kn("Note"), "Create", &ck("comment.create"))
        .proving("context", a.clone())
        .proving("other", b.clone());
    assert_eq!(command.proof_for("context").unwrap().expose(), a.expose());
    assert_eq!(command.proof_for("other").unwrap().expose(), b.expose());
    // none for this parameter: not shown - the proof of ANOTHER parameter is not taken
    let none = command.proof_for("body").unwrap_err();
    assert_eq!((none.kind().key(), none.status().code()), (NOT_SHOWN, 403));
    // two for one parameter: refused before any redeem
    let twice = command.clone().proving("context", b.clone());
    assert_eq!(
        twice.proof_for("context").unwrap_err().kind().key(),
        "bad-arguments"
    );
    // too many: every parameter is refused, also one that has exactly one
    let mut many = Command::new(kn("Note"), "Create", &ck("comment.create")).proving("context", a);
    for n in 0..PROOFS_MAX {
        many = many.proving(&format!("p{n}"), b.clone());
    }
    assert_eq!(
        many.proof_for("context").unwrap_err().kind().key(),
        "bad-arguments"
    );
    // exactly the maximum is still taken
    assert_eq!(command.proofs.len(), 2);
    // what is stored or replayed carries none
    let stored = command.without_proofs();
    assert_eq!(stored.proofs.len(), 0);
    assert_eq!(
        stored.proof_for("context").unwrap_err().kind().key(),
        NOT_SHOWN
    );
}

/// A provider with a bug: it answers a sight for another record than was asked.
struct Sloppy;

impl Keyed for Sloppy {
    fn key(&self) -> &'static str {
        "net.fs.sloppy"
    }
}

impl Dispatch for Sloppy {
    fn send(&self, _command: Command) -> Reply<'_, Applied> {
        Box::pin(async { Ok(Applied::default()) })
    }

    fn page<'a>(&'a self, _kind: &'a KindName, _query: PageQuery) -> Reply<'a, Page> {
        Box::pin(async { Ok(Page::default()) })
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        Box::pin(async move { Ok(Node::new(ask.kind.as_str(), &ask.root)) })
    }

    fn redeem(&self, redeem: Redeem) -> Reply<'_, Sight> {
        let kind = redeem.expected().kind().clone();
        Box::pin(async move { Sight::new(&ObjectRef::new(kind, "another-record"), "get") })
    }
}

impl Link for Sloppy {
    fn kinds(&self) -> Vec<KindName> {
        vec![kn("Card")]
    }
}

#[test]
fn the_router_believes_only_the_sight_that_was_expected() {
    let mut bus = Router::new();
    bus.add(Box::new(Sloppy)).unwrap();
    let expected = Sight::new(&ObjectRef::new(kn("Card"), "c1"), "get").unwrap();
    let redeem = Redeem::new(
        Proof::new("t0ken").unwrap(),
        expected,
        Actor::Person,
        sample(),
    );
    let no = now(bus.redeem(redeem)).unwrap_err();
    assert_eq!(
        (no.kind().key(), no.status().code(), no.detail()),
        (NOT_SHOWN, 403, "")
    );
}
