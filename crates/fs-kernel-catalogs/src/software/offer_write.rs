//! Pattern: Data Mapper – [`Offered`] to the tree, one function per part. Deviation: none. Feature `link`.

use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::Node;
use fs_kernel_types::BasicValue;

use super::{
    Artifact, Mirror, OFFER_KIND, OfferField, OfferId, OfferPart, Offered, Released, Requirement,
};

/// A node of one part below `parent`, the `index`th child of it.
fn node(parent: &str, index: usize, part: OfferPart) -> Node {
    let mut node = Node::new(OFFER_KIND, &format!("{parent}#{index}"));
    put(&mut node, OfferField::PART, part.as_str());
    node
}

fn put(node: &mut Node, field: OfferField, text: &str) {
    node.values.push(Value::new(field.as_str(), text));
}

fn release(parent: &str, index: usize, released: &Released) -> Node {
    let mut out = node(parent, index, OfferPart::RELEASE);
    put(&mut out, OfferField::VERSION, released.version.as_str());
    let development = if released.development { "yes" } else { "no" };
    put(&mut out, OfferField::DEVELOPMENT, development);
    if let Some(date) = &released.date {
        put(&mut out, OfferField::DATE, date);
    }
    let id = out.id.clone();
    out.children = released
        .artifacts
        .iter()
        .enumerate()
        .map(|(i, a)| artifact(&id, i, a))
        .collect();
    out
}

fn artifact(parent: &str, index: usize, file: &Artifact) -> Node {
    let mut out = node(parent, index, OfferPart::ARTIFACT);
    put(&mut out, OfferField::NAME, file.cell.package.as_str());
    put(&mut out, OfferField::VERSION, file.cell.version.as_str());
    put(&mut out, OfferField::TARGET, &file.cell.target.to_string());
    put(&mut out, OfferField::DIGEST, file.digest.as_str());
    put(&mut out, OfferField::SIZE, &file.size.to_string());
    if let Some(size) = file.installed_size {
        put(&mut out, OfferField::INSTALLED_SIZE, &size.to_string());
    }
    let kind = file.signature.as_ref().map_or("-", |s| s.kind.as_str());
    put(&mut out, OfferField::SIGNATURE_KIND, kind);
    if let Some(url) = file.signature.as_ref().and_then(|s| s.url.as_deref()) {
        put(&mut out, OfferField::SIGNATURE_URL, url);
    }
    let id = out.id.clone();
    out.children = file
        .mirrors
        .iter()
        .filter(|m| m.state.offered())
        .enumerate()
        .map(|(i, m)| mirror(&id, i, m))
        .collect();
    out
}

fn mirror(parent: &str, index: usize, copy: &Mirror) -> Node {
    let mut out = node(parent, index, OfferPart::MIRROR);
    put(&mut out, OfferField::DESTINATION, &copy.destination.0);
    put(&mut out, OfferField::URL, &copy.url);
    out
}

fn requirement(parent: &str, index: usize, needed: &Requirement) -> Node {
    let mut out = node(parent, index, OfferPart::REQUIREMENT);
    put(&mut out, OfferField::NAME, needed.name.as_str());
    match &needed.release {
        None => put(&mut out, OfferField::COMPARE, "-"),
        Some((compare, version)) => {
            put(&mut out, OfferField::COMPARE, compare.as_str());
            put(&mut out, OfferField::VERSION, version.as_str());
        }
    }
    out
}

impl Offered {
    /// The tree of this offer, rooted at `id`. Only offered mirrors are written.
    #[must_use]
    pub fn to_node(&self, id: &OfferId) -> Node {
        let (offer, from) = (self.offer(), self.provenance());
        let mut root = Node::new(OFFER_KIND, id.as_str());
        put(&mut root, OfferField::PART, OfferPart::OFFER.as_str());
        put(&mut root, OfferField::NAME, offer.name.as_str());
        if let Some(title) = offer.title.untagged() {
            put(&mut root, OfferField::TITLE, &title.canonical());
        }
        put(&mut root, OfferField::ORDER, self.order().as_str());
        put(&mut root, OfferField::SOURCE, &from.source().0);
        let accepted = from.accepted();
        put(&mut root, OfferField::SERIAL, &accepted.serial.to_string());
        put(&mut root, OfferField::CATALOG, accepted.digest.as_str());
        for name in from.vouched() {
            put(&mut root, OfferField::VOUCHED, name.as_str());
        }
        let at = id.as_str();
        let mut children: Vec<Node> = Vec::new();
        for released in &offer.releases {
            children.push(release(at, children.len(), released));
        }
        for needed in &offer.requires {
            children.push(requirement(at, children.len(), needed));
        }
        for (key, value) in &offer.properties {
            let mut fact = node(at, children.len(), OfferPart::PROPERTY);
            put(&mut fact, OfferField::NAME, key);
            put(&mut fact, OfferField::VALUE, value);
            children.push(fact);
        }
        root.children = children;
        root
    }
}
