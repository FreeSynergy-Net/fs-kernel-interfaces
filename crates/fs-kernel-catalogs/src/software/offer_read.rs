//! Pattern: Data Mapper – the tree to [`Offered`]: parse, don't validate. What is cut, hidden, doubled or missing
//! anywhere refuses the whole offer; nothing is defaulted. Deviation: none. Feature `link`.

use fs_kernel_interfaces::object::Node;
use fs_kernel_signing::{Digest, SignatureKind};
use fs_kernel_types::{BasicValue, Text};

use super::{
    Artifact, Cell, Compare, DestinationId, Mirror, MirrorState, OFFER_DEPTH, OFFER_KIND, Offer,
    OfferField as Field, OfferPart, Offered, OrderKey, Provenance, Release, Released, Requirement,
    SignatureRef, TargetId, TreeProblem, TrustName,
};
use fs_kernel_os::PackageName;

use crate::{Line, Seen, SourceId};

/// The checks that hold for every node, before anything is read out of it. Bounded: nothing deeper than the shape.
fn sound(node: &Node, level: u32) -> Result<(), TreeProblem> {
    if node.kind != OFFER_KIND || level > OFFER_DEPTH {
        return Err(TreeProblem::Misplaced);
    }
    if !node.more.is_empty() {
        return Err(TreeProblem::Incomplete);
    }
    if let Some(hidden) = node.hidden.first() {
        let known = Field::ALL.into_iter().find(|f| f.as_str() == hidden.path);
        return Err(known.map_or(TreeProblem::Misplaced, TreeProblem::Missing));
    }
    for field in Field::ALL.into_iter().filter(|f| *f != Field::VOUCHED) {
        let given = node.values.iter().filter(|v| v.path == field.as_str());
        if given.count() > 1 {
            return Err(TreeProblem::Unreadable(field));
        }
    }
    node.children.iter().try_for_each(|c| sound(c, level + 1))
}

fn maybe(node: &Node, field: Field) -> Option<&str> {
    node.values
        .iter()
        .find(|v| v.path == field.as_str())
        .map(|v| v.text.as_str())
}

fn text(node: &Node, field: Field) -> Result<&str, TreeProblem> {
    maybe(node, field).ok_or(TreeProblem::Missing(field))
}

/// The demanded field, turned into its object by `make`.
fn read<'a, T>(
    node: &'a Node,
    field: Field,
    make: impl FnOnce(&'a str) -> Option<T>,
) -> Result<T, TreeProblem> {
    make(text(node, field)?).ok_or(TreeProblem::Unreadable(field))
}

fn filled(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}

fn number(text: &str) -> Option<u64> {
    let digits = text.bytes().all(|b| b.is_ascii_digit());
    digits.then(|| text.parse().ok()).flatten()
}

fn part(node: &Node) -> Result<&str, TreeProblem> {
    text(node, Field::PART)
}

/// The node has no children.
fn leaf(node: &Node) -> Result<(), TreeProblem> {
    node.children
        .is_empty()
        .then_some(())
        .ok_or(TreeProblem::Misplaced)
}

fn mirror(node: &Node) -> Result<Mirror, TreeProblem> {
    if part(node)? != OfferPart::MIRROR.as_str() {
        return Err(TreeProblem::Misplaced);
    }
    leaf(node)?;
    Ok(Mirror {
        destination: DestinationId(read(node, Field::DESTINATION, filled)?),
        url: read(node, Field::URL, filled)?,
        state: MirrorState::Live,
    })
}

fn signature(node: &Node) -> Result<Option<SignatureRef>, TreeProblem> {
    let url = maybe(node, Field::SIGNATURE_URL);
    let bad_url = TreeProblem::Unreadable(Field::SIGNATURE_URL);
    if text(node, Field::SIGNATURE_KIND)? == "-" {
        return url.map_or(Ok(None), |_| Err(bad_url));
    }
    Ok(Some(SignatureRef {
        kind: read(node, Field::SIGNATURE_KIND, SignatureKind::new)?,
        url: url.map(|u| filled(u).ok_or(bad_url)).transpose()?,
    }))
}

fn artifact(node: &Node) -> Result<Artifact, TreeProblem> {
    if part(node)? != OfferPart::ARTIFACT.as_str() {
        return Err(TreeProblem::Misplaced);
    }
    let installed = Field::INSTALLED_SIZE;
    Ok(Artifact {
        // The cell as it was SENT, never filled from the nodes above: a check "this file is of this offer" must
        // have something to compare.
        cell: Cell {
            package: read(node, Field::NAME, PackageName::new)?,
            version: read(node, Field::VERSION, Release::new)?,
            target: read(node, Field::TARGET, TargetId::parse)?,
        },
        digest: read(node, Field::DIGEST, |t| Digest::parse(t).ok())?,
        size: read(node, Field::SIZE, number)?,
        installed_size: maybe(node, installed)
            .map(|t| number(t).ok_or(TreeProblem::Unreadable(installed)))
            .transpose()?,
        signature: signature(node)?,
        mirrors: node.children.iter().map(mirror).collect::<Result<_, _>>()?,
    })
}

fn release(node: &Node) -> Result<Released, TreeProblem> {
    let mut released = Released::new(read(node, Field::VERSION, Release::new)?);
    released.development = read(node, Field::DEVELOPMENT, |t| match t {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    })?;
    released.date = maybe(node, Field::DATE).map(str::to_owned);
    released.artifacts = node
        .children
        .iter()
        .map(artifact)
        .collect::<Result<_, _>>()?;
    Ok(released)
}

fn requirement(node: &Node) -> Result<Requirement, TreeProblem> {
    leaf(node)?;
    let name = read(node, Field::NAME, PackageName::new)?;
    if text(node, Field::COMPARE)? == "-" {
        let unbounded = maybe(node, Field::VERSION).is_none();
        return unbounded
            .then(|| Requirement::any(name))
            .ok_or(TreeProblem::Unreadable(Field::VERSION));
    }
    let compare = read(node, Field::COMPARE, Compare::parse)?;
    let version = read(node, Field::VERSION, Release::new)?;
    Ok(Requirement::of(name, compare, version))
}

fn provenance(root: &Node) -> Result<Provenance, TreeProblem> {
    let source = SourceId(read(root, Field::SOURCE, filled)?);
    let accepted = Seen {
        serial: read(root, Field::SERIAL, number)?,
        digest: read(root, Field::CATALOG, |t| Digest::parse(t).ok())?,
    };
    let vouched = root
        .values
        .iter()
        .filter(|v| v.path == Field::VOUCHED.as_str())
        .map(|v| TrustName::new(&v.text).ok_or(TreeProblem::Unreadable(Field::VOUCHED)))
        .collect::<Result<Vec<_>, _>>()?;
    if vouched.is_empty() {
        return Err(TreeProblem::Missing(Field::VOUCHED));
    }
    Ok(Provenance::new(source, accepted, vouched))
}

/// One child of the root into its place in the offer.
fn child(offer: &mut Offer, node: &Node) -> Result<(), TreeProblem> {
    // The parts that may hang on the offer: a closed set of this form version, told apart here and nowhere else.
    match part(node)? {
        p if p == OfferPart::RELEASE.as_str() => offer.releases.push(release(node)?),
        p if p == OfferPart::REQUIREMENT.as_str() => offer.requires.push(requirement(node)?),
        p if p == OfferPart::PROPERTY.as_str() => {
            leaf(node)?;
            let key = read(node, Field::NAME, filled)?;
            let value = text(node, Field::VALUE)?.to_owned();
            if offer.properties.insert(key, value).is_some() {
                return Err(TreeProblem::Unreadable(Field::NAME));
            }
        }
        _ => return Err(TreeProblem::Misplaced),
    }
    Ok(())
}

impl Offered {
    /// Reads a tree.
    ///
    /// # Errors
    /// [`TreeProblem`]: the first thing that is missing or wrong; no part of the offer is given then.
    pub fn from_node(node: &Node) -> Result<Self, TreeProblem> {
        sound(node, 0)?;
        if part(node)? != OfferPart::OFFER.as_str() {
            return Err(TreeProblem::Misplaced);
        }
        let title = match maybe(node, Field::TITLE) {
            None => Line::default(),
            Some(t) => {
                Line::plain(Text::parse(t).map_err(|_| TreeProblem::Unreadable(Field::TITLE))?)
            }
        };
        let mut offer = Offer::new(read(node, Field::NAME, PackageName::new)?, title);
        let order = read(node, Field::ORDER, OrderKey::new)?;
        let from = provenance(node)?;
        node.children
            .iter()
            .try_for_each(|c| child(&mut offer, c))?;
        Ok(Self::new(offer, order, from))
    }
}
