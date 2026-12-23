//! The offers of a resolved kind: absent words never show, locked words carry a reason, the order holds; and the kit catches
//! a source that breaks a row.

use fs_kernel_decision::{NeedKey, Needed};
use fs_kernel_interfaces::module::RecordId;
use fs_kernel_interfaces::object::{
    FakeOffers, Locked, Offer, Offers, OffersScope, OffersSource, Reply, Resolved, check_offers,
    check_offers_hidden, check_offers_value,
};
use fs_kernel_types::ObjectName;
use fs_kernel_types::contract_name::{CheckedName, CommandWord, KindName, WorkflowName};
use futures::executor::block_on;

fn word(text: &str) -> CommandWord {
    CommandWord::parse(text).expect("sample word")
}

fn offer(text: &str, flow: &str) -> Resolved {
    Resolved::Offered(Offer::new(
        word(text),
        WorkflowName::parse(flow).expect("sample workflow"),
    ))
}

fn locked(text: &str) -> Resolved {
    Resolved::Locked(Locked::new(
        word(text),
        ObjectName::parse("rule.delete.in-use").expect("sample name"),
    ))
}

fn scope() -> OffersScope {
    OffersScope::of_kind(KindName::parse("person").expect("sample kind"))
}

#[test]
fn absent_words_are_dropped_and_order_is_kept() {
    let offers = Offers::from_resolved([
        offer("create", "object.create.direct"),
        Resolved::Absent(word("archive")),
        locked("delete"),
        offer("update", "object.update.direct"),
    ]);
    let offered: Vec<_> = offers.offered().map(|o| o.word().to_string()).collect();
    assert_eq!(offered, ["create", "update"]);
    assert_eq!(offers.locked().count(), 1);
    assert!(offers.workflow_of(&word("archive")).is_none());
    assert_eq!(
        offers
            .workflow_of(&word("create"))
            .map(WorkflowName::as_str),
        Some("object.create.direct")
    );
    assert!(offers.workflow_of(&word("delete")).is_none());
    assert!(offers.reason_of(&word("delete")).is_some());
}

#[test]
fn the_safer_answer_wins_for_one_word() {
    let offers = Offers::from_resolved([
        offer("delete", "object.delete.direct"),
        locked("delete"),
        offer("move", "object.move.direct"),
        Resolved::Absent(word("move")),
    ]);
    assert_eq!(offers.offered().count(), 0);
    assert_eq!(offers.locked().count(), 1);
    let broken = check_offers_value(&offers);
    assert!(broken.is_empty(), "{broken:?}");
}

#[test]
fn locked_keeps_what_is_missing() {
    let lock = Locked::new(
        word("delete"),
        ObjectName::parse("rule.delete.in-use").expect("name"),
    )
    .lacking([Needed::of(NeedKey::fixed("holder.confirm"))]);
    assert_eq!(
        lock.missing(),
        [Needed::of(NeedKey::fixed("holder.confirm"))]
    );
}

#[test]
fn the_fake_passes_the_kit_and_a_record_scope_works() {
    let source = FakeOffers::answering(vec![
        offer("create", "object.create.direct"),
        locked("delete"),
        Resolved::Absent(word("archive")),
    ]);
    let broken = block_on(check_offers(&source, &scope(), &[word("archive")]));
    assert!(broken.is_empty(), "{broken:?}");
    let record = OffersScope::of_record(
        KindName::parse("person").expect("kind"),
        RecordId::parse("urn:rec:1").expect("id"),
    );
    assert!(record.record().is_some());
    assert!(block_on(source.offers(&record)).is_ok());
}

/// A source that offers a word it should have dropped (it ignores `absent`) and changes its answer.
struct Leaky;

impl OffersSource for Leaky {
    fn offers(&self, _scope: &OffersScope) -> Reply<'_, Offers> {
        let offers = Offers::from_resolved([offer("archive", "object.archive.direct")]);
        Box::pin(async move { Ok(offers) })
    }
}

#[test]
fn the_kit_catches_an_absent_word_that_shows() {
    let broken = block_on(check_offers(&Leaky, &scope(), &[word("archive")]));
    assert!(
        broken.iter().any(|row| row.starts_with("OF5")),
        "{broken:?}"
    );
}

#[test]
fn the_kit_catches_a_need_listed_twice() {
    let need = || Needed::of(NeedKey::fixed("holder.confirm"));
    let offers = Offers::from_resolved([Resolved::Locked(
        Locked::new(
            word("delete"),
            ObjectName::parse("rule.delete.in-use").expect("name"),
        )
        .lacking([need(), need()]),
    )]);
    assert_eq!(
        check_offers_value(&offers),
        ["OF7 a locked word lists each thing it waits for once"]
    );
}

/// A door that decides again at invoke: only the words it still allows pass.
struct Door {
    allowed: Vec<CommandWord>,
}

impl Door {
    fn invoke(&self, offer: &Offer) -> Result<(), &'static str> {
        if self.allowed.contains(offer.word()) {
            Ok(())
        } else {
            Err("refused")
        }
    }
}

#[test]
fn an_offer_is_never_a_permission_the_door_decides_again() {
    let source = FakeOffers::answering(vec![offer("delete", "object.delete.direct")]);
    let offers = block_on(source.offers(&scope())).expect("answered");
    let offered: Vec<_> = offers.offered().collect();
    assert_eq!(offered.len(), 1);
    let door = Door {
        allowed: Vec::new(),
    };
    assert_eq!(door.invoke(offered[0]), Err("refused"));
    assert_eq!(block_on(source.offers(&scope())).expect("again"), offers);
    assert_eq!(door.invoke(offered[0]), Err("refused"));
}

fn hidden_scope() -> OffersScope {
    OffersScope::of_record(
        KindName::parse("person").expect("kind"),
        RecordId::parse("urn:rec:secret").expect("id"),
    )
}

fn unknown_scope() -> OffersScope {
    OffersScope::of_kind(KindName::parse("ghost").expect("kind"))
}

#[test]
fn a_hidden_record_answers_like_an_unknown_kind() {
    let source = FakeOffers::answering(vec![offer("create", "object.create.direct")])
        .knowing(vec![KindName::parse("person").expect("kind")])
        .hiding(RecordId::parse("urn:rec:secret").expect("id"));
    assert!(
        block_on(source.offers(&hidden_scope()))
            .expect("a")
            .offered()
            .next()
            .is_none()
    );
    assert_eq!(
        block_on(source.offers(&unknown_scope())).expect("b"),
        Offers::none()
    );
    let broken = block_on(check_offers_hidden(
        &source,
        &hidden_scope(),
        &unknown_scope(),
    ));
    assert!(broken.is_empty(), "{broken:?}");
}

#[test]
fn the_kit_catches_a_hidden_record_that_shows_something() {
    // `Leaky` answers the same words for any scope, so the hidden record differs from nothing at all? No: it differs from
    // the unknown kind only if the unknown kind answers none; model that with a source that knows only one kind.
    struct Oracle;
    impl OffersSource for Oracle {
        fn offers(&self, scope: &OffersScope) -> Reply<'_, Offers> {
            let offers = if scope.record().is_some() {
                Offers::from_resolved([locked("delete")])
            } else {
                Offers::none()
            };
            Box::pin(async move { Ok(offers) })
        }
    }
    let broken = block_on(check_offers_hidden(
        &Oracle,
        &hidden_scope(),
        &unknown_scope(),
    ));
    assert!(
        broken.iter().any(|row| row.starts_with("OF8")),
        "{broken:?}"
    );
}
