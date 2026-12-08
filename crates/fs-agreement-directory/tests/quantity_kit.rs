//! The `IntentQuantity` kit of `proposals_v1` over the ledger of the agreement fake.
//! Pattern: Contract test.
use fs_agreement_directory::agreements_v1::{BasicValue, Measure, Reference};
use fs_agreement_directory::fake::{FakeDesk, FakeQuantity};
use fs_conformance::{Options, run};
use fs_proposal_directory::conformance::{
    QuantityCase, QuantityFixture, QuantitySuite, quantity_rows,
};
use fs_proposal_directory::proposals_v1::IntentQuantity;

struct Home {
    quantity: FakeQuantity,
    case: QuantityCase,
}

impl QuantityFixture for Home {
    fn quantity(&self) -> &dyn IntentQuantity {
        &self.quantity
    }
    fn case(&self) -> &QuantityCase {
        &self.case
    }
}

fn pieces(count: &str) -> Measure {
    use fs_types::{Decimal, UnitRef};
    Measure::new(Decimal::parse(count).unwrap(), UnitRef::ece("C62").unwrap())
}

#[tokio::test]
async fn the_ledger_of_the_agreement_fake_conforms() {
    let desk = FakeDesk::new();
    let intent = Reference::parse("https://market.example/intents/i1").unwrap();
    desk.set_capacity(intent.clone(), pieces("3"));
    let mut home = Home {
        quantity: desk.quantity(),
        case: QuantityCase {
            intent,
            amount: pieces("2"),
            other: pieces("1"),
            too_much: pieces("4"),
            closed: None,
        },
    };
    // The fake has no proposals, so it has no proposal that is not open.
    let mut options = Options::default();
    options.skip.push(quantity_rows::CLOSED);
    let report = run(&QuantitySuite, &mut home, &options).await;
    assert!(report.is_conformant(), "{report:?}");
    assert_eq!(report.skipped.len(), 1);
}
