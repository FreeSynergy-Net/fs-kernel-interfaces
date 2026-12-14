//! Pattern: Template Method – a fixed list of rows: here the rows of the mapping between an offer and the tree.
//! What travels comes back; whatever is cut, hidden, doubled, missing or out of place refuses the whole offer.
//! Feature `link`.

use fs_kernel_interfaces::forms::{self, Relation};
use fs_kernel_interfaces::module::{HiddenField, HiddenReason, Value};
use fs_kernel_interfaces::object::Node;

use crate::conformance::Report;
use crate::software::{
    OFFER_FORM, OfferField as F, OfferId, OfferPart as P, OfferRef, Offered, TreeProblem,
};

/// Every field a node of a part must have.
const DEMANDED: [(P, &[F]); 6] = [
    (
        P::OFFER,
        &[
            F::PART,
            F::NAME,
            F::ORDER,
            F::SOURCE,
            F::SERIAL,
            F::CATALOG,
            F::VOUCHED,
        ],
    ),
    (P::RELEASE, &[F::PART, F::VERSION, F::DEVELOPMENT]),
    (
        P::ARTIFACT,
        &[
            F::PART,
            F::NAME,
            F::VERSION,
            F::TARGET,
            F::DIGEST,
            F::SIZE,
            F::SIGNATURE_KIND,
        ],
    ),
    (P::MIRROR, &[F::PART, F::DESTINATION, F::URL]),
    (P::REQUIREMENT, &[F::PART, F::NAME, F::COMPARE]),
    (P::PROPERTY, &[F::PART, F::NAME, F::VALUE]),
];

/// The first node of `part`, the root included.
fn first(node: &mut Node, part: P) -> Option<&mut Node> {
    let is = |v: &Value| v.path == F::PART.as_str() && v.text == part.as_str();
    if node.values.iter().any(is) {
        return Some(node);
    }
    node.children.iter_mut().find_map(|c| first(c, part))
}

/// What reading says after `change` was done to the first node of `part`.
fn after(good: &Node, part: P, change: impl FnOnce(&mut Node)) -> Option<TreeProblem> {
    let mut node = good.clone();
    change(first(&mut node, part)?);
    Offered::from_node(&node).err()
}

fn set(node: &mut Node, field: F, text: &str) {
    node.values.retain(|v| v.path != field.as_str());
    node.values.push(Value::new(field.as_str(), text));
}

fn fields(report: &mut Report, good: &Node) {
    for (part, demanded) in DEMANDED {
        for field in demanded {
            let problem = after(good, part, |n| {
                n.values.retain(|v| v.path != field.as_str());
            });
            report.ensure(
                problem == Some(TreeProblem::Missing(*field)),
                &format!(
                    "codec: {} without {} is refused",
                    part.as_str(),
                    field.as_str()
                ),
            );
        }
    }
}

fn cut_and_hidden(report: &mut Report, good: &Node) {
    for part in [P::OFFER, P::RELEASE, P::ARTIFACT, P::MIRROR] {
        report.ensure(
            after(good, part, |n| n.more = "next".into()) == Some(TreeProblem::Incomplete),
            &format!("codec: a tree cut at the {} is refused", part.as_str()),
        );
    }
    for (part, field) in [
        (P::ARTIFACT, F::SIGNATURE_URL),
        (P::ARTIFACT, F::INSTALLED_SIZE),
        (P::RELEASE, F::DATE),
        (P::RELEASE, F::DEVELOPMENT),
    ] {
        let problem = after(good, part, |n| {
            n.values.retain(|v| v.path != field.as_str());
            n.hidden
                .push(HiddenField::new(field.as_str(), HiddenReason::NoRight));
        });
        report.ensure(
            problem == Some(TreeProblem::Missing(field)),
            &format!("codec: a hidden {} is refused", field.as_str()),
        );
    }
}

fn exact(report: &mut Report, good: &Node) {
    let unsigned = after(good, P::ARTIFACT, |n| {
        set(n, F::SIGNATURE_KIND, "-");
        set(n, F::SIGNATURE_URL, "https://example.org/a.asc");
    });
    report.ensure(
        unsigned == Some(TreeProblem::Unreadable(F::SIGNATURE_URL)),
        "codec: no signature and a signature address is refused",
    );
    for (part, field) in [
        (P::OFFER, F::SOURCE),
        (P::ARTIFACT, F::DIGEST),
        (P::ARTIFACT, F::SIGNATURE_KIND),
    ] {
        let twice = after(good, part, |n| {
            let again = n.values.iter().find(|v| v.path == field.as_str()).cloned();
            n.values.extend(again);
        });
        report.ensure(
            twice == Some(TreeProblem::Unreadable(field)),
            &format!("codec: {} twice is refused", field.as_str()),
        );
    }
    report.ensure(
        after(good, P::OFFER, |n| set(n, F::VOUCHED, "two names"))
            == Some(TreeProblem::Unreadable(F::VOUCHED)),
        "codec: who vouched is one plain name per value",
    );
    report.ensure(
        after(good, P::RELEASE, |n| set(n, F::DEVELOPMENT, "true"))
            == Some(TreeProblem::Unreadable(F::DEVELOPMENT)),
        "codec: development is yes or no",
    );
    report.ensure(
        after(good, P::REQUIREMENT, |n| {
            set(n, F::COMPARE, "-");
            set(n, F::VERSION, "1.0.0");
        }) == Some(TreeProblem::Unreadable(F::VERSION)),
        "codec: any release and a version is refused",
    );
    report.ensure(
        after(good, P::ARTIFACT, |n| n.kind = "Other".into()) == Some(TreeProblem::Misplaced),
        "codec: a node of another kind is refused",
    );
    report.ensure(
        after(good, P::ARTIFACT, |n| set(n, F::PART, P::MIRROR.as_str()))
            == Some(TreeProblem::Misplaced),
        "codec: a part in the wrong place is refused",
    );
}

/// The form and the words are one thing: every field is a channel, every channel but the record set is a field,
/// and the tree hangs on `parent`.
fn form(report: &mut Report) {
    let Some(form) = forms::find_key(OFFER_FORM) else {
        report.ensure(false, "form: it is in the catalog of forms");
        return;
    };
    for field in F::ALL {
        report.ensure(
            form.channel(field.as_str()).is_some(),
            &format!("form: {} is a channel", field.as_str()),
        );
    }
    report.ensure(
        form.channels.len() == F::ALL.len() + 1,
        "form: no channel without a field",
    );
    report.ensure(
        matches!(form.relations.as_slice(), [Relation::Parent { channel }] if channel == F::PARENT.as_str()),
        "form: the tree hangs on parent",
    );
}

/// The rules of the mapping. `sample` must hold only what travels, only offered mirrors, and of every part at least
/// one: a release with a date and a signed artifact with a detached signature, an installed size and a mirror, a
/// requirement and a property.
#[must_use]
pub fn run_offer_codec(sample: &Offered) -> Report {
    let mut report = Report::default();
    let asked = OfferRef::any_source(sample.offer().name.clone());
    let id = OfferId::of(&asked);
    let good = sample.to_node(&id);
    for (part, _) in DEMANDED {
        report.ensure(
            first(&mut good.clone(), part).is_some(),
            &format!("codec: the sample has a {}", part.as_str()),
        );
    }
    report.ensure(
        Offered::from_node(&good).as_ref() == Ok(sample),
        "codec: round trip",
    );
    report.ensure(
        id.asked().as_ref() == Some(&asked),
        "codec: the identity round trips",
    );
    fields(&mut report, &good);
    cut_and_hidden(&mut report, &good);
    exact(&mut report, &good);
    form(&mut report);
    report
}
