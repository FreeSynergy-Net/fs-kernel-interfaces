//! The doubles both bridge tests use: a link with facts behind it, leaves, and the condition combinators as one value.

#![allow(dead_code)] // each of the two test binaries uses its part

use fs_kernel_interfaces::module::kinds;
use std::cell::Cell;
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_kernel_interfaces::decision::{Needed, Pending, Ruling};
use fs_kernel_interfaces::module::{Applied, Page, PageQuery, Refusal};
use fs_kernel_interfaces::object::{
    All, Answer, Answering, Any, CheckedName, Command, Condition, Dispatch, Fulfilled, KindName,
    Node, Not, Reply, TreeAsk, Unfulfilled,
};
use fs_kernel_types::Utc;

pub fn now<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("a test future waited"),
    }
}

/// What a read through the link finds.
#[derive(Clone, Copy)]
pub enum Found {
    Total(u64),
    NoTotal,
    Refused,
}

/// The facts behind the link, and how often something was sent.
pub struct World {
    found: Found,
    pub written: Cell<usize>,
}

pub fn world(found: Found) -> World {
    World {
        found,
        written: Cell::new(0),
    }
}

fn refused() -> Refusal {
    Refusal::saying(&kinds::UNAVAILABLE, "no facts")
}

impl Dispatch for World {
    fn send(&self, _: Command) -> Reply<'_, Applied> {
        self.written.set(self.written.get() + 1);
        Box::pin(async { Err(refused()) })
    }

    fn page<'a>(&'a self, _: &'a KindName, _: PageQuery) -> Reply<'a, Page> {
        Box::pin(async move {
            let mut page = Page::default();
            page.total = match self.found {
                Found::Total(total) => Some(total),
                Found::NoTotal => None,
                Found::Refused => return Err(refused()),
            };
            Ok(page)
        })
    }

    fn tree(&self, _: TreeAsk) -> Reply<'_, Node> {
        Box::pin(async { Err(refused()) })
    }
}

/// A leaf that reads: something found is yes, nothing found is no, what cannot be read is open.
pub struct Reads;

impl Condition for Reads {
    fn fulfilled<'a>(&'a self, bus: &'a dyn Dispatch, _: Utc) -> Answering<'a> {
        Box::pin(async move {
            let kind = KindName::parse("Task").expect("a kind name");
            match bus.page(&kind, PageQuery::default()).await {
                Ok(page) => match page.total {
                    Some(0) => Answer::No,
                    Some(_) => Answer::Yes,
                    None => Answer::Open,
                },
                Err(_) => Answer::Open,
            }
        })
    }
}

pub type Part = Box<dyn Condition>;
pub type Shape = fn(Vec<Part>) -> Part;

/// A condition combinator over its leaves. The combinators of the contract hold `Box<dyn Condition>` and are therefore
/// not `Send + Sync`; this holds what to build and builds it when asked.
pub struct Built<L>(pub Shape, pub L);

impl<L: Fn() -> Vec<Part>> Condition for Built<L> {
    fn fulfilled<'a>(&'a self, bus: &'a dyn Dispatch, at: Utc) -> Answering<'a> {
        Box::pin(async move { (self.0)((self.1)()).fulfilled(bus, at).await })
    }
}

pub fn all(parts: Vec<Part>) -> Part {
    Box::new(All::of(parts).expect("parts"))
}

pub fn any(parts: Vec<Part>) -> Part {
    Box::new(Any::of(parts).expect("parts"))
}

pub fn not(mut parts: Vec<Part>) -> Part {
    Box::new(Not::of(parts.swap_remove(0)))
}

pub fn waiting() -> Ruling<Fulfilled, Unfulfilled> {
    Ruling::NotYet(Pending::missing(Needed::unreadable()))
}
