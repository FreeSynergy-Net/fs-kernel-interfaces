//! Pattern: Adapter – [`Offers`] over the ONE link standard ([`ByLink`]). The mapping between [`Offered`] and the
//! tree is its own Data Mapper (`offer_write`, `offer_read`). Deviation: none. Feature `link`.
//!
//! The shape of the tree: the offer; below it its releases (newest first), requirements and properties; below a
//! release its artifacts; below an artifact its offered mirrors. Every node has the kind [`OFFER_KIND`], says its
//! [`OfferPart`](super::OfferPart) and its fields are [`OfferField`](super::OfferField)s.
//!
//! What travels: name, untranslated title, releases (version, date, development, artifacts), requirements,
//! properties. What does NOT travel (empty after reading): summary, long text, release notes, screenshots,
//! `provides`, formats, services - they are for showing and searching, which stays with the catalog.

use fs_interfaces::module::Refusal;
use fs_interfaces::object::{Disclosure, Dispatch, TreeAsk};

use super::{
    OfferField, OfferRef, OfferRefusal, OfferReply, Offered, Offers, PackageName, TreeProblem,
};
use crate::SourceId;

/// The kind the catalog serves offers as (AS2 type `fs:SoftwareOffer`).
pub const OFFER_KIND: &str = "SoftwareOffer";
/// The form the tree is asked for.
pub const OFFER_FORM: &str = "offer@1.0.0";
/// Levels below the root: release, artifact, mirror.
pub const OFFER_DEPTH: u32 = 3;
/// The kind of refusal the serving side gives for an offer it does not hold.
pub const REFUSED_UNKNOWN: &str = "not-found";
/// The kind of refusal the serving side gives while it has no accepted catalog file.
pub const REFUSED_NOT_READ: &str = "not-ready";

/// The identity of the root record of an [`OfferRef`]: `<package>` or `<package>/<source id>` (a package name holds
/// no `/`, so the first one divides).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OfferId(String);

impl OfferId {
    /// The identity of what is asked.
    #[must_use]
    pub fn of(asked: &OfferRef) -> Self {
        let package = asked.package().as_str();
        Self(match asked.source() {
            None => package.to_owned(),
            Some(source) => format!("{package}/{}", source.0),
        })
    }

    /// Takes the identity as it came over the wire; the check is in [`OfferId::asked`].
    #[must_use]
    pub fn new(wire: &str) -> Self {
        Self(wire.to_owned())
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// What is asked by this identity; `None` when it is none (the serving side answers "unknown").
    #[must_use]
    pub fn asked(&self) -> Option<OfferRef> {
        let (name, source) = match self.0.split_once('/') {
            Some((name, source)) => (name, Some(source)),
            None => (self.0.as_str(), None),
        };
        let package = PackageName::new(name).filter(|p| p.as_str() == name)?;
        match source {
            None => Some(OfferRef::any_source(package)),
            Some("") => None,
            Some(source) => Some(OfferRef::from_source(SourceId(source.to_owned()), package)),
        }
    }
}

/// What a refusal of the link means. Only the two words the contract names say something about the offer; every
/// other one (forbidden, unsupported, bad arguments, a word nobody knows) is "no way to the catalog".
#[allow(deprecated)] // Reads the word as sent: moving to `kind()` would change the answer for a half-filled one; goes with the fields.
fn refused(no: &Refusal) -> OfferRefusal {
    match no.kind.as_str() {
        REFUSED_UNKNOWN => OfferRefusal::Unknown,
        REFUSED_NOT_READ => OfferRefusal::NotRead,
        _ => OfferRefusal::Unreachable,
    }
}

/// Pattern: Adapter - [`Offers`] over a link: asks the tree [`OFFER_FORM`] of [`OFFER_KIND`], reads it with
/// [`Offered::from_node`] and gives it only when its root is the one asked and [`OfferRef::accepts`] it. It only
/// ever reads: no command, no proof. One tree, one catalog file: it follows no cursor.
#[derive(Debug)]
pub struct ByLink<D: Dispatch> {
    link: D,
}

impl<D: Dispatch> ByLink<D> {
    /// Over this link (the read link a composition root hands to the installer).
    #[must_use]
    pub fn new(link: D) -> Self {
        Self { link }
    }
}

impl<D: Dispatch> Offers for ByLink<D> {
    fn offer<'a>(&'a self, asked: &'a OfferRef) -> OfferReply<'a> {
        Box::pin(async move {
            let id = OfferId::of(asked);
            let fields = OfferField::ALL.map(OfferField::as_str);
            let mut ask = TreeAsk::new(OFFER_FORM, OFFER_DEPTH, Disclosure::only(fields));
            OFFER_KIND.clone_into(&mut ask.kind);
            id.as_str().clone_into(&mut ask.root);
            let node = self.link.tree(ask).await.map_err(|no| refused(&no))?;
            let offered = Offered::from_node(&node).map_err(OfferRefusal::Broken)?;
            if node.id == id.as_str() && asked.accepts(&offered) {
                Ok(offered)
            } else {
                Err(OfferRefusal::Broken(TreeProblem::OtherOffer))
            }
        })
    }
}
