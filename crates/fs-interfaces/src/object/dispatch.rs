//! The link: one way to reach a module, in the process or behind a socket.
//!
//! Pattern: Proxy (Remote Proxy and its in-process twin) + Front Controller ([`Router`]) - the caller holds a [`Dispatch`] and
//! cannot tell the link mode. Deviation: the mode is not a global state and not an enum to match; it is WHICH [`Link`] objects the
//! composition root registers (fixed at build time where the platform demands it, e.g. everything in one process on iOS).
//! Rule: the link mode never changes the meaning. Both kinds of link end in `fs_rpc::Guarded`, so rights, record and report are equal.

use std::future::Future;
use std::pin::Pin;

use crate::module::{Applied, Page, PageQuery, Refusal};

use super::{Command, Keyed, Node, Registry, TreeAsk};

/// The answer of a link: a boxed local future (not `Send`: modules run in a `LocalSet`), refusals as values.
pub type Reply<'a, T> = Pin<Box<dyn Future<Output = Result<T, Refusal>> + 'a>>;

/// Pattern: Proxy - the caller-side face of a module: send a command, read a page, read a tree. Nothing else reaches a module.
/// The sender is never an argument: the link knows its connection, the receiving end stamps it.
pub trait Dispatch {
    /// Send a command; the answer names the change.
    fn send(&self, command: Command) -> Reply<'_, Applied>;

    /// Read one page of records of `kind` (queries live in the module of the kind, never in an object).
    fn page<'a>(&'a self, kind: &'a str, query: PageQuery) -> Reply<'a, Page>;

    /// Read a tree: a view of the graph from a chosen root.
    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node>;
}

/// Pattern: Proxy (one registered link) - a [`Dispatch`] that says which kinds it serves. Its key is the provider (`AppStream` id).
/// Implementations live in `fs-rpc`: one that calls `Guarded<M>` directly (linked) and one that speaks `FormSource` (socket).
///
/// Security rule for the linked one: it is given its context by the composition root, ONCE, and that context is the proven owner of
/// the process. Whatever fronts an AI or another unproven sender (MCP, an import, a bot seat) never shares that link: it gets a link
/// of its own whose context is `Actor::Bot`. "Same process" is never a proof of "same person".
pub trait Link: Dispatch + Keyed {
    /// Whether this link serves objects of `kind`.
    fn serves(&self, kind: &str) -> bool;
}

/// Pattern: Front Controller - the one [`Dispatch`] a program holds; it finds the link of the kind. Exactly one link per kind:
/// if two links say they serve a kind, the router refuses the kind (`ambiguous-kind` 409) instead of picking one, so a link that
/// was loaded later can never take over a kind silently.
#[derive(Debug, Default)]
pub struct Router {
    links: Registry<dyn Link>,
}

impl Router {
    /// A router over `links`.
    #[must_use]
    pub fn new(links: Registry<dyn Link>) -> Self {
        Self { links }
    }

    /// The links (to add one that was loaded later).
    pub fn links_mut(&mut self) -> &mut Registry<dyn Link> {
        &mut self.links
    }

    #[allow(clippy::result_large_err)]
    fn link(&self, kind: &str) -> Result<&dyn Link, Refusal> {
        let mut serving = self.links.iter().filter(|l| l.serves(kind));
        match (serving.next(), serving.next()) {
            (Some(link), None) => Ok(link),
            (None, _) => Err(refusal("unknown-kind", 404, kind)),
            (Some(_), Some(_)) => Err(refusal("ambiguous-kind", 409, kind)),
        }
    }
}

fn refusal(kind: &str, status: u16, detail: &str) -> Refusal {
    Refusal {
        kind: kind.into(),
        status,
        detail: detail.into(),
        conflict: None,
    }
}

impl Dispatch for Router {
    fn send(&self, command: Command) -> Reply<'_, Applied> {
        match self.link(&command.kind) {
            Ok(link) => link.send(command),
            Err(no) => Box::pin(async move { Err(no) }),
        }
    }

    fn page<'a>(&'a self, kind: &'a str, query: PageQuery) -> Reply<'a, Page> {
        match self.link(kind) {
            Ok(link) => link.page(kind, query),
            Err(no) => Box::pin(async move { Err(no) }),
        }
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        match self.link(&ask.kind) {
            Ok(link) => link.tree(ask),
            Err(no) => Box::pin(async move { Err(no) }),
        }
    }
}
