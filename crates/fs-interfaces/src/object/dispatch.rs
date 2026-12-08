//! The link: one way to reach a module, in the process or behind a socket.
//!
//! Pattern: Proxy (Remote Proxy and its in-process twin) + Front Controller ([`Router`]) - the caller holds a [`Dispatch`] and
//! cannot tell the link mode. Deviation: the mode is not a global state and not an enum to match; it is WHICH [`Link`] objects the
//! composition root registers (fixed at build time where the platform demands it, e.g. everything in one process on iOS).
//! Rule: the link mode never changes the meaning. Both kinds of link end in `fs_rpc::Guarded`, so rights, record and report are equal.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use fs_types::TypeProblem;
use fs_types::contract_name::{CheckedName, KindName};

use crate::module::{Applied, Page, PageQuery, Refusal};

use super::{Command, Keyed, Node, Proof, ProofAsk, Redeem, Registry, Sight, TreeAsk, not_shown};

/// The answer of a link: a boxed local future (not `Send`: modules run in a `LocalSet`), refusals as values.
pub type Reply<'a, T> = Pin<Box<dyn Future<Output = Result<T, Refusal>> + 'a>>;

/// Pattern: Proxy - the caller-side face of a module: send a command, read a page, read a tree. Nothing else reaches a module.
/// The sender is never an argument: the link knows its connection, the receiving end stamps it.
pub trait Dispatch {
    /// Send a command; the answer names the change.
    fn send(&self, command: Command) -> Reply<'_, Applied>;

    /// Read one page of records of `kind` (queries live in the module of the kind, never in an object).
    fn page<'a>(&'a self, kind: &'a str, query: PageQuery) -> Reply<'a, Page>;

    /// [`Dispatch::page`] with the kind as a checked name; new code calls this one.
    fn page_of<'a>(&'a self, kind: &'a KindName, query: PageQuery) -> Reply<'a, Page> {
        self.page(kind.as_str(), query)
    }

    /// Read a tree: a view of the graph from a chosen root.
    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node>;

    /// Ask the owner of an object for a [`Proof`] that the asker of THIS link may see it (rules: `object::proof`).
    /// The default is a link that issues none: `unsupported` 501 - which says nothing about any object.
    fn prove(&self, ask: ProofAsk) -> Reply<'_, Proof> {
        let _ = ask;
        Box::pin(async { Err(Refusal::of("unsupported", 501, "prove")) })
    }

    /// Redeem a proof at the owner of the object it is expected to be about. The answer is the sight that was proven,
    /// or [`NOT_SHOWN`](super::NOT_SHOWN) for every reason there is. The default redeems nothing.
    fn redeem(&self, redeem: Redeem) -> Reply<'_, Sight> {
        let _ = redeem;
        Box::pin(async { Err(not_shown()) })
    }
}

/// Pattern: Proxy (one registered link) - a [`Dispatch`] that names the kinds it serves. Its key is the provider (`AppStream` id).
/// Implementations live in `fs-rpc`: one that calls `Guarded<M>` directly (linked) and one that speaks `FormSource` (socket).
///
/// Security rule for the linked one: it is given its context by the composition root, ONCE, and that context is the proven owner of
/// the process. Whatever fronts an AI or another unproven sender (MCP, an import, a bot seat) never shares that link: it gets a link
/// of its own whose context is `Actor::Bot`. "Same process" is never a proof of "same person".
pub trait Link: Dispatch + Keyed {
    /// The kinds this link serves. Asked ONCE, when the link is added to a [`Router`]; a later change of the answer has no effect.
    fn kinds(&self) -> Vec<String>;

    /// [`Link::kinds`] as checked names; new code asks this one.
    ///
    /// # Errors
    /// One of the kinds is no [`KindName`]: none is handed out, a list with a gap would hide the bad one.
    fn kind_names(&self) -> Result<Vec<KindName>, TypeProblem> {
        self.kinds()
            .iter()
            .map(|kind| KindName::parse(kind))
            .collect()
    }
}

/// Pattern: Front Controller - the one [`Dispatch`] a program holds; it finds the link of the kind. Exactly one link per kind, fixed
/// when the link is added: a link that claims a kind another link already serves is refused as a whole ([`Router::add`]), so a link
/// loaded later can neither take a kind over nor take it down, and the conflict shows at the start, not at the first command.
#[derive(Debug, Default)]
pub struct Router {
    links: Registry<dyn Link>,
    by_kind: BTreeMap<String, String>,
}

impl Router {
    /// A router without links.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a link for the kinds it names.
    ///
    /// # Errors
    /// `ambiguous-kind` 409: one of its kinds is served already (the detail names it); `link-refused` 409: its key is empty or
    /// taken. Nothing changed in either case.
    #[allow(clippy::result_large_err)]
    pub fn add(&mut self, link: Box<dyn Link>) -> Result<&mut Self, Refusal> {
        let kinds = link.kinds();
        if let Some(taken) = kinds.iter().find(|k| self.by_kind.contains_key(*k)) {
            return Err(Refusal::of("ambiguous-kind", 409, taken));
        }
        let key = self
            .links
            .insert(link)
            .map_err(|no| Refusal::of("link-refused", 409, no.code()))?;
        self.by_kind
            .extend(kinds.into_iter().map(|kind| (kind, key.clone())));
        Ok(self)
    }

    #[allow(clippy::result_large_err)]
    fn link(&self, kind: &str) -> Result<&dyn Link, Refusal> {
        self.by_kind
            .get(kind)
            .and_then(|key| self.links.get(key))
            .ok_or_else(|| Refusal::of("unknown-kind", 404, kind))
    }

    /// The answer of the link of `kind` to `ask`, or the refusal as an answer.
    fn via<'a, T: 'a>(
        &'a self,
        kind: &str,
        ask: impl FnOnce(&'a dyn Link) -> Reply<'a, T>,
    ) -> Reply<'a, T> {
        match self.link(kind) {
            Ok(link) => ask(link),
            Err(no) => Box::pin(async move { Err(no) }),
        }
    }
}

impl Dispatch for Router {
    fn send(&self, command: Command) -> Reply<'_, Applied> {
        self.via(&command.kind.clone(), |link| link.send(command))
    }

    fn page<'a>(&'a self, kind: &'a str, query: PageQuery) -> Reply<'a, Page> {
        self.via(kind, |link| link.page(kind, query))
    }

    fn tree(&self, ask: TreeAsk) -> Reply<'_, Node> {
        self.via(&ask.kind.clone(), |link| link.tree(ask))
    }

    fn prove(&self, ask: ProofAsk) -> Reply<'_, Proof> {
        let kind = ask.sight().kind().to_owned();
        self.via(&kind, |link| link.prove(ask))
    }

    /// By the KIND the redeemer expects, never by anything the proof says: only the provider of that kind is asked. A
    /// kind nobody serves is [`NOT_SHOWN`](super::NOT_SHOWN) like every other refusal - and so is an answer that is not
    /// exactly the sight that was expected: a provider that answers for another record, kind or word is not believed.
    fn redeem(&self, redeem: Redeem) -> Reply<'_, Sight> {
        let Ok(link) = self.link(redeem.expected().kind()) else {
            return Box::pin(async { Err(not_shown()) });
        };
        let expected = redeem.expected().clone();
        let answer = link.redeem(redeem);
        Box::pin(async move {
            match answer.await {
                Ok(sight) if sight == expected => Ok(sight),
                _ => Err(not_shown()),
            }
        })
    }
}
