//! Pattern: Value Object – what is asked of a catalog ([`OfferRef`]) and what it answers ([`Offered`]): the offer
//! together with where it comes from. Deviation: none.

use fs_kernel_os::PackageName;

use super::{Offer, VersionOrder};
use crate::{Seen, SourceId, Vouched};

/// Which offer is asked: a package, from one source or from whichever the catalog chooses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferRef {
    source: Option<SourceId>,
    package: PackageName,
}

impl OfferRef {
    /// The package from whichever source the catalog chooses: the first enabled one in list order (the reference
    /// first) that holds it.
    #[must_use]
    pub fn any_source(package: PackageName) -> Self {
        Self {
            source: None,
            package,
        }
    }

    /// The package from this source and no other (an update: the installed record keeps its source).
    #[must_use]
    pub fn from_source(source: SourceId, package: PackageName) -> Self {
        Self {
            source: Some(source),
            package,
        }
    }

    /// The source that is demanded; `None` = the catalog chooses.
    #[must_use]
    pub fn source(&self) -> Option<&SourceId> {
        self.source.as_ref()
    }

    /// The package.
    #[must_use]
    pub fn package(&self) -> &PackageName {
        &self.package
    }

    /// Whether `offered` is an answer to this question: the same package, and the demanded source when there is one.
    /// A consumer believes no answer this says no to.
    #[must_use]
    pub fn accepts(&self, offered: &Offered) -> bool {
        offered.offer.name == self.package
            && self
                .source
                .as_ref()
                .is_none_or(|source| source == offered.from.source())
    }
}

/// Lower case, digits and `-`, 1 to 64.
fn plain(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    !name.is_empty() && name.len() <= 64 && name.chars().all(allowed)
}

/// The key of the [`VersionOrder`] a catalog follows (`appstream`), as an object: it travels with the offer, so that
/// "never below the installed release" is asked of the order the catalog named.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OrderKey(String);

impl OrderKey {
    /// By name (lower case, digits and `-`, 1 to 64); `None` for anything else.
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        plain(name).then(|| Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether `order` is the one named here.
    #[must_use]
    pub fn names(&self, order: &dyn VersionOrder) -> bool {
        order.key() == self.0
    }
}

/// The name of who vouched for a catalog file: the key of a trust object (`openpgp-catalog`, `tuf`), as
/// [`Vouched::by_key`] gives it. It is NOT the name of a signing key and nobody looks a key up with it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TrustName(String);

impl TrustName {
    /// Who gave this proof; `None` when its key is not a plain name.
    #[must_use]
    pub fn of(vouched: &Vouched) -> Option<Self> {
        Self::new(vouched.by_key())
    }

    /// By name (lower case, digits and `-`, 1 to 64); `None` for anything else.
    #[must_use]
    pub fn new(name: &str) -> Option<Self> {
        plain(name).then(|| Self(name.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where an offer comes from: the source, the catalog file that was accepted from it and who vouched for that file.
/// For the record of a job and for the person; it is no proof by itself and replaces no check of an artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance {
    source: SourceId,
    accepted: Seen,
    vouched: Vec<TrustName>,
}

impl Provenance {
    /// From `source`, out of the `accepted` file (its serial and hash), vouched for by `vouched`.
    #[must_use]
    pub fn new(source: SourceId, accepted: Seen, vouched: Vec<TrustName>) -> Self {
        Self {
            source,
            accepted,
            vouched,
        }
    }

    /// The source.
    #[must_use]
    pub fn source(&self) -> &SourceId {
        &self.source
    }

    /// Serial and hash of the catalog file.
    #[must_use]
    pub fn accepted(&self) -> &Seen {
        &self.accepted
    }

    /// The names under which the file was vouched for.
    #[must_use]
    pub fn vouched(&self) -> &[TrustName] {
        &self.vouched
    }
}

/// One offer as a catalog answers it. Only entries of an accepted catalog file are ever answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offered {
    offer: Offer,
    order: OrderKey,
    from: Provenance,
}

impl Offered {
    /// The offer, the version order of its catalog and where it comes from.
    #[must_use]
    pub fn new(offer: Offer, order: OrderKey, from: Provenance) -> Self {
        Self { offer, order, from }
    }

    /// The offer. When it came over a link only what travels is there: summary, long text, release notes,
    /// screenshots, `provides`, formats and services are EMPTY then, and no check may read them without a new
    /// version of the form that carries them.
    #[must_use]
    pub fn offer(&self) -> &Offer {
        &self.offer
    }

    /// The version order of the catalog.
    #[must_use]
    pub fn order(&self) -> &OrderKey {
        &self.order
    }

    /// Where it comes from.
    #[must_use]
    pub fn provenance(&self) -> &Provenance {
        &self.from
    }
}
