//! Pattern: Template Method – a fixed list of rows: here the rows of [`ByLink`], what a refusal of the link means
//! and that only the asked offer is given. Feature `link`.

use fs_kernel_interfaces::module::{Applied, Page, PageQuery, Refusal};
use fs_kernel_interfaces::object::{Command, Dispatch, KindName, Node, Reply, TreeAsk};

use fs_kernel_os::PackageName;

use crate::SourceId;
use crate::conformance::Report;
use crate::software::{
    ByLink, OfferId, OfferRef, OfferRefusal, Offered, Offers, REFUSED_NOT_READ, REFUSED_UNKNOWN,
    TreeProblem,
};

/// A link that answers every tree the same way.
struct Fixed(Result<Node, Refusal>);

impl Dispatch for Fixed {
    fn send(&self, _: Command) -> Reply<'_, Applied> {
        Box::pin(async { Err(Refusal::forbidden("read-only")) })
    }

    fn page<'a>(&'a self, _: &'a KindName, _: PageQuery) -> Reply<'a, Page> {
        Box::pin(async { Err(Refusal::from_wire("unsupported", 501, "page", None)) })
    }

    fn tree(&self, _: TreeAsk) -> Reply<'_, Node> {
        let answer = self.0.clone();
        Box::pin(async move { answer })
    }
}

async fn ask(answer: Result<Node, Refusal>, asked: &OfferRef) -> Result<Offered, OfferRefusal> {
    ByLink::new(Fixed(answer)).offer(asked).await
}

/// The rules of the adapter. `sample` as for [`run_offer_codec`](crate::conformance::run_offer_codec); `other` is a package and
/// `elsewhere` a source the sample is not of.
pub async fn run_offer_link(sample: &Offered, other: PackageName, elsewhere: SourceId) -> Report {
    let mut report = Report::default();
    let name = sample.offer().name.clone();
    let asked = OfferRef::any_source(name.clone());
    let good = sample.to_node(&OfferId::of(&asked));
    report.ensure(
        ask(Ok(good.clone()), &asked).await.as_ref() == Ok(sample),
        "link: the asked offer is given",
    );
    for (word, status, meant) in [
        (REFUSED_UNKNOWN, 404, OfferRefusal::Unknown),
        (REFUSED_NOT_READ, 503, OfferRefusal::NotRead),
        ("forbidden", 403, OfferRefusal::Unreachable),
        ("unsupported", 501, OfferRefusal::Unreachable),
        ("bad-arguments", 400, OfferRefusal::Unreachable),
        ("unknown-kind", 404, OfferRefusal::Unreachable),
    ] {
        report.ensure(
            ask(Err(Refusal::from_wire(word, status, "", None)), &asked).await == Err(meant),
            &format!("link: what {word} means"),
        );
    }
    let wrong = Err(OfferRefusal::Broken(TreeProblem::OtherOffer));
    let foreign = OfferRef::any_source(other);
    report.ensure(
        ask(Ok(good.clone()), &foreign).await == wrong,
        "link: the node of another package is refused",
    );
    let demanded = OfferRef::from_source(elsewhere, name);
    let renamed = sample.to_node(&OfferId::of(&demanded));
    report.ensure(
        ask(Ok(renamed), &demanded).await == wrong,
        "link: the same package from another source is refused",
    );
    let mut moved = good;
    moved.id.push('x');
    report.ensure(
        ask(Ok(moved), &asked).await == wrong,
        "link: another root than the asked one is refused",
    );
    report
}
