//! `object::proof`: the values, the fixed floor of provable words, and how the router carries `prove` and `redeem`.
//!
//! Pattern: Test Spy (`Owner` writes down what reached it). The table that issues and redeems lives in fs-rpc and is
//! tested there; here only what the contract itself decides.

use fs_kernel_interfaces::object::CommandKey;
use fs_kernel_interfaces::object::{CheckedName, KindName, ObjectRef};
use std::cell::RefCell;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_interfaces::module::{Actor, Applied, Page, PageQuery};
use fs_kernel_interfaces::object::{
    Command, Dispatch, Keyed, Link, NOT_SHOWN, Node, PROOF_MAX, PROVABLE, Proof, ProofAsk, Redeem,
    Reply, Router, Sight, TreeAsk,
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

type Seen = Rc<RefCell<Vec<String>>>;

/// The provider of one kind. It issues and redeems (`proofs`) or keeps the defaults of the contract.
struct Owner {
    key: &'static str,
    kind: &'static str,
    proofs: bool,
    seen: Seen,
}

impl Keyed for Owner {
    fn key(&self) -> &str {
        self.key
    }
}

impl Dispatch for Owner {
    fn send(&self, _command: Command) -> Reply<'_, Applied> {
        Box::pin(async { Ok(Applied::default()) })
    }

    fn page<'a>(&'a self, _kind: &'a KindName, _query: PageQuery) -> Reply<'a, Page> {
        Box::pin(async { Ok(Page::default()) })
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        Box::pin(async move { Ok(Node::new(ask.kind.as_str(), &ask.root)) })
    }

    fn prove(&self, ask: ProofAsk) -> Reply<'_, Proof> {
        if !self.proofs {
            // the default of the contract
            return Dispatch::prove(&Plain, ask);
        }
        self.seen.borrow_mut().push(format!(
            "{} prove {} for {}",
            self.key,
            ask.sight().record(),
            ask.audience()
        ));
        Box::pin(async { Ok(Proof::new("t0ken").unwrap()) })
    }

    fn redeem(&self, redeem: Redeem) -> Reply<'_, Sight> {
        if !self.proofs {
            return Dispatch::redeem(&Plain, redeem);
        }
        self.seen.borrow_mut().push(format!(
            "{} redeem {}",
            self.key,
            redeem.expected().record()
        ));
        Box::pin(async move { Ok(redeem.expected().clone()) })
    }
}

impl Link for Owner {
    fn kinds(&self) -> Vec<KindName> {
        vec![kn(self.kind)]
    }
}

/// A link that overrides nothing: the defaults of the contract.
struct Plain;

impl Dispatch for Plain {
    fn send(&self, _command: Command) -> Reply<'_, Applied> {
        Box::pin(async { Ok(Applied::default()) })
    }

    fn page<'a>(&'a self, _kind: &'a KindName, _query: PageQuery) -> Reply<'a, Page> {
        Box::pin(async { Ok(Page::default()) })
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        Box::pin(async move { Ok(Node::new(ask.kind.as_str(), &ask.root)) })
    }
}

fn bus(seen: &Seen) -> Router {
    let mut bus = Router::new();
    for (key, kind, proofs) in [
        ("net.fs.planning", "Task", true),
        ("net.fs.evil", "Note", true),
        ("net.fs.old", "Event", false),
    ] {
        bus.add(Box::new(Owner {
            key,
            kind,
            proofs,
            seen: seen.clone(),
        }))
        .unwrap();
    }
    bus
}

#[test]
fn the_provable_words_lie_inside_the_read_set_of_the_data() {
    let sets = FunctionSets::shipped();
    let set = sets.get("records.read").expect("the set exists");
    let read = sets.functions_of("records.read", set.version);
    assert_eq!(
        PROVABLE,
        ["get"],
        "version 1: may see ONE record, nothing else"
    );
    for word in PROVABLE.iter().copied() {
        let function = read.iter().find(|f| f.word == word);
        let function = function.unwrap_or_else(|| panic!("{word} is no word of records.read"));
        assert_eq!(function.access, "read", "{word}");
    }
}

#[test]
fn a_sight_is_only_for_a_read_word_and_names_kind_and_record() {
    assert!(Sight::new(&ObjectRef::new(kn("Task"), "t1"), "get").is_ok());
    for word in [
        "list",
        "search",
        "delete",
        "update",
        "create",
        "purge",
        "member.add",
        "",
        "get ",
    ] {
        let no = Sight::new(&ObjectRef::new(kn("Task"), "t1"), word).unwrap_err();
        assert_eq!(no.kind().key(), "unprovable-word", "{word:?}");
    }
    assert_eq!(
        Sight::new(&ObjectRef::new(kn("Task"), ""), "get")
            .unwrap_err()
            .kind()
            .key(),
        "bad-arguments"
    );
}

#[test]
fn a_proof_is_bounded_plain_text_and_never_printed() {
    assert!(Proof::new("").is_none());
    assert!(Proof::new("with space").is_none());
    assert!(Proof::new("line\nbreak").is_none());
    assert!(Proof::new("gr\u{fc}n").is_none());
    assert!(Proof::new(&"a".repeat(PROOF_MAX)).is_some());
    assert!(Proof::new(&"a".repeat(PROOF_MAX + 1)).is_none());
    let proof = Proof::new("s3cret-t0ken").unwrap();
    assert_eq!(proof.expose(), "s3cret-t0ken");
    let shown = format!(
        "{proof:?} {:?}",
        Command::new(kn("Note"), "Create", &ck("comment.create")).proving("context", proof.clone())
    );
    assert!(!shown.contains("s3cret"), "{shown}");
}

#[test]
fn the_router_asks_the_provider_of_the_kind_and_nobody_else() {
    let seen = Seen::default();
    let bus = bus(&seen);
    let sight = Sight::new(&ObjectRef::new(kn("Task"), "t1"), "get").unwrap();
    let proof = now(bus.prove(ProofAsk::new(sight.clone(), "net.fs.comment"))).unwrap();
    // redeemed where the KIND lives, whatever the proof says and whoever issued it
    let redeem = Redeem::new(proof, sight.clone(), Actor::Person, sample());
    assert_eq!(now(bus.redeem(redeem)).unwrap(), sight);
    assert_eq!(
        *seen.borrow(),
        [
            "net.fs.planning prove t1 for net.fs.comment",
            "net.fs.planning redeem t1"
        ],
        "the provider of Note was never asked about a Task"
    );
}

#[test]
fn every_refusal_of_redeem_is_the_one_word() {
    let seen = Seen::default();
    let bus = bus(&seen);
    let proof = Proof::new("t0ken").unwrap();
    // a kind nobody serves, and a provider that knows no proofs: the same answer
    for kind in ["Ghost", "Event"] {
        let sight = Sight::new(&ObjectRef::new(kn(kind), "x"), "get").unwrap();
        let no = now(bus.redeem(Redeem::new(proof.clone(), sight, Actor::Person, sample())));
        let no = no.unwrap_err();
        assert_eq!(
            (no.kind().key(), no.status().code(), no.detail()),
            (NOT_SHOWN, 403, ""),
            "{kind}"
        );
    }
    // a provider that issues none says so; that tells nothing about an object
    let sight = Sight::new(&ObjectRef::new(kn("Event"), "x"), "get").unwrap();
    let no = now(bus.prove(ProofAsk::new(sight, "net.fs.comment"))).unwrap_err();
    assert_eq!((no.kind().key(), no.status().code()), ("unsupported", 501));
    assert!(seen.borrow().is_empty());
}
