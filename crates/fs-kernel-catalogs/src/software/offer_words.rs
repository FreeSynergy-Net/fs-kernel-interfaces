//! Pattern: Value Object – the words of an offer on the wire (which part a node is, which field it carries) and what
//! can be wrong with them. Defined ONCE: the catalog that serves and the installer that reads use these objects and
//! no string of their own. Deviation: none.

/// Which part of an offer a node is, said by its field [`OfferField::PART`]. Not by the node's kind or role: the
/// generic tree door gives every node the kind of the record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OfferPart(&'static str);

impl OfferPart {
    /// The root: name, title, version order, provenance.
    pub const OFFER: Self = Self("offer");
    /// A child of the offer: one release, newest first.
    pub const RELEASE: Self = Self("release");
    /// A child of a release: one file.
    pub const ARTIFACT: Self = Self("artifact");
    /// A child of an artifact: one offered copy.
    pub const MIRROR: Self = Self("mirror");
    /// A child of the offer: one other package it needs.
    pub const REQUIREMENT: Self = Self("requirement");
    /// A child of the offer: one named fact of [`Offer::properties`](super::Offer).
    pub const PROPERTY: Self = Self("property");

    /// The word.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

/// One field of a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OfferField(&'static str);

impl OfferField {
    /// Every node but the root, as the door writes it: the record above. Not read here: the tree says it.
    pub const PARENT: Self = Self("parent");
    /// Every node: its [`OfferPart`].
    pub const PART: Self = Self("part");
    /// Offer: the package. Artifact: the package of its cell. Requirement: the needed package. Property: its key.
    pub const NAME: Self = Self("name");
    /// Offer: the title, untranslated.
    pub const TITLE: Self = Self("title");
    /// Offer: the key of the version order.
    pub const ORDER: Self = Self("order");
    /// Offer: the id of the source.
    pub const SOURCE: Self = Self("source");
    /// Offer: the serial of the catalog file.
    pub const SERIAL: Self = Self("serial");
    /// Offer: the SHA-256 of the catalog file.
    pub const CATALOG: Self = Self("catalog");
    /// Offer: who vouched, one value per name (the only field that repeats).
    pub const VOUCHED: Self = Self("vouched");
    /// Release: its version. Artifact: the version of its cell. Requirement: the required release, when one is.
    pub const VERSION: Self = Self("version");
    /// Release: the day it came out, when the file names it.
    pub const DATE: Self = Self("date");
    /// Release: `yes` for a release that is not final, else `no`. Never left out.
    pub const DEVELOPMENT: Self = Self("development");
    /// Artifact: the target of its cell.
    pub const TARGET: Self = Self("target");
    /// Artifact: SHA-256. Never defaulted.
    pub const DIGEST: Self = Self("digest");
    /// Artifact: size in bytes. Never defaulted.
    pub const SIZE: Self = Self("size");
    /// Artifact: size on disk, when the file names it.
    pub const INSTALLED_SIZE: Self = Self("installed-size");
    /// Artifact: the kind of signature, or `-` for an artifact the catalog holds without one. Always present: a
    /// missing field is a broken node, never "unsigned".
    pub const SIGNATURE_KIND: Self = Self("signature-kind");
    /// Artifact: address of a detached signature.
    pub const SIGNATURE_URL: Self = Self("signature-url");
    /// Mirror: the destination.
    pub const DESTINATION: Self = Self("destination");
    /// Mirror: the address.
    pub const URL: Self = Self("url");
    /// Requirement: the comparison word, with [`OfferField::VERSION`]; `-` and no version for "any release". Never left out.
    pub const COMPARE: Self = Self("compare");
    /// Property: its value.
    pub const VALUE: Self = Self("value");

    /// Every field there is; the channels of the form `offer@1.0.0`.
    pub const ALL: [Self; 22] = [
        Self::PARENT,
        Self::PART,
        Self::NAME,
        Self::TITLE,
        Self::ORDER,
        Self::SOURCE,
        Self::SERIAL,
        Self::CATALOG,
        Self::VOUCHED,
        Self::VERSION,
        Self::DATE,
        Self::DEVELOPMENT,
        Self::TARGET,
        Self::DIGEST,
        Self::SIZE,
        Self::INSTALLED_SIZE,
        Self::SIGNATURE_KIND,
        Self::SIGNATURE_URL,
        Self::DESTINATION,
        Self::URL,
        Self::COMPARE,
        Self::VALUE,
    ];

    /// The word.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

/// Why an answer is not an offer. Parse, don't validate: nothing is mended, defaulted or left out.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TreeProblem {
    /// A field that must be there is not (also: hidden by the door).
    Missing(OfferField),
    /// A field is there and is not what it says.
    Unreadable(OfferField),
    /// A node hangs where its part does not belong, or has a part nobody knows.
    Misplaced,
    /// The door cut the tree (`more` is set): half an offer is no offer.
    Incomplete,
    /// The answer is a good offer, but not of the package or source that was asked.
    OtherOffer,
}
