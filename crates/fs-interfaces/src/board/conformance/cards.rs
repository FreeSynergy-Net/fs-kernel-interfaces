//! The rows of `CardSource`, the fixture and the suite.
//!
//! Pattern: Strategy - each implementor supplies its source and its samples behind [`CardFixture`].

use fs_conformance::{Need, Rule, Suite, SuiteId};

use super::row::{Checked, Not, hold, row};
use crate::board::{Card, CardAsk, CardSource, Source};
use crate::module::Context;
use crate::object::{Disclosure, Object, ObjectRef};

/// The samples of a run.
#[derive(Clone, Debug)]
pub struct CardCase {
    /// An asker who sees the cards of the world, those of `unseen` included.
    pub who: Context,
    /// An asker who must not see the cards of `unseen`.
    pub stranger: Context,
    /// A source this implementor serves; it has at least two cards for `who`.
    pub served: Source,
    /// More sources it must refuse (an unknown filter leaf ...); another kind and an unknown `by` are made by the kit.
    pub refused: Vec<Source>,
    /// Some fields, not all, of the kind.
    pub asks: Disclosure,
    /// Cards `who` sees and `stranger` must not.
    pub unseen: Vec<ObjectRef>,
}

/// Pattern: Strategy - one implementor of [`CardSource`], as the kit sees it.
pub trait CardFixture {
    /// The source.
    fn source(&self) -> &dyn CardSource;
    /// The samples.
    fn case(&self) -> &CardCase;
}

pub mod rows {
    //! The ids of the rows of [`CardSuite`](super::CardSuite).
    use fs_conformance::RuleId;
    /// The key is the kind of the served source.
    pub const KEY: RuleId = RuleId::new("cards.key-is-kind");
    /// What `serves` accepts is read.
    pub const SERVES: RuleId = RuleId::new("cards.serves");
    /// What cannot be served is refused by `serves` and by `cards`, alike.
    pub const REFUSES: RuleId = RuleId::new("cards.refuses-alike");
    /// Pages keep the limit, end, and give no card twice.
    pub const PAGES: RuleId = RuleId::new("cards.pages");
    /// Every card is of the kind of the source.
    pub const OWN_KIND: RuleId = RuleId::new("cards.own-kind");
    /// Asked nothing, given no field.
    pub const UNASKED: RuleId = RuleId::new("cards.nothing-unasked");
    /// Only asked fields are given or named as hidden.
    pub const ONLY_ASKED: RuleId = RuleId::new("cards.only-asked");
    /// A card the asker may not see is absent.
    pub const HIDDEN: RuleId = RuleId::new("cards.hidden-absent");
}
use rows::{HIDDEN, KEY, ONLY_ASKED, OWN_KIND, PAGES, REFUSES, SERVES, UNASKED};

const PAGES_MAX: usize = 1000;

/// Every card `who` gets of the served source, page by page.
async fn all(
    f: &dyn CardFixture,
    who: &Context,
    asked: &Disclosure,
    limit: u32,
) -> Result<Vec<Card>, Not> {
    let mut cursor = String::new();
    let mut out = Vec::new();
    for _ in 0..PAGES_MAX {
        let ask = CardAsk::new(who, &f.case().served)
            .asking(asked.clone())
            .page(&cursor, limit);
        let page = f
            .source()
            .cards(ask)
            .await
            .map_err(|_| Not::Broke("a served source is refused"))?;
        hold(
            limit == 0 || page.cards.len() <= limit as usize,
            "a page over the limit",
        )?;
        out.extend(page.cards);
        if page.next.is_empty() {
            return Ok(out);
        }
        cursor = page.next;
    }
    Err(Not::Broke("the pages never end"))
}

async fn key<F: CardFixture>(f: &F) -> Checked {
    hold(
        f.source().key() == f.case().served.kind,
        "the key is not the kind of the source",
    )
}

async fn serves<F: CardFixture>(f: &F) -> Checked {
    hold(
        f.source().serves(&f.case().served).is_ok(),
        "serves refuses the served source",
    )?;
    all(f, &f.case().who, &Disclosure::default(), 0)
        .await
        .map(|_| ())
}

async fn refuses<F: CardFixture>(f: &F) -> Checked {
    let served = &f.case().served;
    let other_kind = Source::new(&format!("{}-of-the-kit", served.kind), &served.by);
    let unknown_by = Source::new(&served.kind, "no-such-field-of-the-kit");
    for source in [&other_kind, &unknown_by]
        .into_iter()
        .chain(&f.case().refused)
    {
        let Err(said) = f.source().serves(source) else {
            return Err(Not::Broke("serves accepts what cannot be served"));
        };
        let Err(read) = f.source().cards(CardAsk::new(&f.case().who, source)).await else {
            return Err(Not::Broke("cards reads what serves refuses"));
        };
        hold(
            said.kind == read.kind && said.status == read.status,
            "serves and cards refuse differently",
        )?;
    }
    Ok(())
}

async fn pages<F: CardFixture>(f: &F) -> Checked {
    let cards = all(f, &f.case().who, &Disclosure::default(), 1).await?;
    if cards.len() < 2 {
        return Err(Not::Missing(Need::new("cards.two-cards")));
    }
    let twice = cards
        .iter()
        .enumerate()
        .any(|(at, card)| cards[..at].iter().any(|c| c.object == card.object));
    hold(!twice, "a card is given twice")
}

async fn own_kind<F: CardFixture>(f: &F) -> Checked {
    let kind = &f.case().served.kind;
    let cards = all(f, &f.case().who, &Disclosure::default(), 0).await?;
    hold(
        cards.iter().all(|card| card.object.kind() == kind),
        "a card of another kind",
    )
}

async fn unasked<F: CardFixture>(f: &F) -> Checked {
    let cards = all(f, &f.case().who, &Disclosure::default(), 0).await?;
    hold(
        cards.iter().all(|c| c.values.is_empty()),
        "a field nobody asked for",
    )
}

async fn only_asked<F: CardFixture>(f: &F) -> Checked {
    let asks = &f.case().asks;
    let cards = all(f, &f.case().who, asks, 0).await?;
    hold(
        cards.iter().all(|c| {
            c.values.iter().all(|v| asks.shows(&v.path))
                && c.hidden.iter().all(|h| asks.shows(&h.path))
        }),
        "a field outside what was asked",
    )
}

async fn hidden<F: CardFixture>(f: &F) -> Checked {
    let unseen = &f.case().unseen;
    if unseen.is_empty() {
        return Err(Not::Missing(Need::new("cards.unseen")));
    }
    let none = Disclosure::default();
    let seen = all(f, &f.case().who, &none, 0).await?;
    hold(
        unseen.iter().all(|u| seen.iter().any(|c| c.object == *u)),
        "the sample is not seen by who may see it",
    )?;
    let strange = all(f, &f.case().stranger, &none, 0).await?;
    hold(
        strange.iter().all(|c| !unseen.contains(&c.object)),
        "a stranger sees a hidden card",
    )
}

row!(Key, CardFixture, KEY, key);
row!(Serves, CardFixture, SERVES, serves);
row!(Refuses, CardFixture, REFUSES, refuses);
row!(Pages, CardFixture, PAGES, pages);
row!(OwnKind, CardFixture, OWN_KIND, own_kind);
row!(Unasked, CardFixture, UNASKED, unasked);
row!(OnlyAsked, CardFixture, ONLY_ASKED, only_asked);
row!(Hidden, CardFixture, HIDDEN, hidden);

/// The rows of [`rows`], for every card source.
#[derive(Clone, Copy, Debug)]
pub struct CardSuite;

impl<F: CardFixture> Suite<F> for CardSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("card-source")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Key),
            Box::new(Serves),
            Box::new(Refuses),
            Box::new(Pages),
            Box::new(OwnKind),
            Box::new(Unasked),
            Box::new(OnlyAsked),
            Box::new(Hidden),
        ]
    }
}
