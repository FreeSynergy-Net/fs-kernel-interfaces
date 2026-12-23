//! The rules of `CardSource`: the key, `serves`, the pages, who sees what, fail closed.
//!
//! Pattern: Template method (the rules of one port, each one a few checks through the trait).

use super::fixture::{CardFixture, CardWorld};
use crate::board::{CardAsk, CardSource};
use crate::object::ObjectRef;
use fs_kernel_fixture_kit::Report;

/// Read every page of `world.source` with `limit`; `None` = a read was refused, a page too long, or the cursor did not end.
async fn read_all(
    s: &dyn CardSource,
    world: &CardWorld,
    limit: u32,
) -> Option<Vec<(ObjectRef, String)>> {
    let mut out = Vec::new();
    let mut cursor = String::new();
    for _ in 0..world.visible.len() + world.hidden.len() + 3 {
        let ask = CardAsk::new(&world.who, &world.source).page(&cursor, limit);
        let page = s.cards(ask).await.ok()?;
        if limit > 0 && page.cards.len() > usize::try_from(limit).unwrap_or(usize::MAX) {
            return None;
        }
        out.extend(page.cards.into_iter().map(|c| (c.object, c.value)));
        if page.next.is_empty() {
            return Some(out);
        }
        cursor = page.next;
    }
    None
}

/// Run ALL rules of `CardSource` against the source of the fixture.
pub async fn run_cards(fixture: &dyn CardFixture) -> Report {
    let (s, world) = (fixture.source(), fixture.world());
    let mut r = Report::default();
    r.ensure(
        world.visible.len() >= 2,
        "world: the fixture holds at least two visible objects",
    );
    r.ensure(
        s.key() == world.source.kind,
        "key: the key is the kind exactly as Source::kind names it",
    );
    let (first, again) = (s.serves(&world.source), s.serves(&world.source));
    r.ensure(
        first.is_ok(),
        "serves: a source of its kind and field is served",
    );
    r.ensure(first == again, "serves: the answer is the same every time");
    let refused = s.serves(&world.refused);
    r.ensure(
        refused.is_err(),
        "serves: an unknown field or filter is refused",
    );
    let cards = s
        .cards(CardAsk::new(&world.who, &world.refused))
        .await
        .map(|_| ());
    r.ensure(
        cards == refused,
        "cards: a source that is not served is refused with the refusal of serves",
    );
    let all = read_all(s, &world, 0).await;
    r.ensure(
        all.as_ref() == Some(&world.visible),
        "cards: every visible object once, in the order of the owner module, with its value",
    );
    let default_page = s.cards(CardAsk::new(&world.who, &world.source)).await;
    r.ensure(
        default_page.as_ref().is_ok_and(|p| p.next.is_empty()),
        "cards: the default page of a short list is the last page",
    );
    let seen = all.unwrap_or_default();
    r.ensure(
        world
            .hidden
            .iter()
            .all(|h| seen.iter().all(|(o, _)| o != h)),
        "cards: an object the asker may not see is absent",
    );
    let one = read_all(s, &world, 1).await;
    r.ensure(
        one.as_ref() == Some(&world.visible),
        "cards: pages of one card hold every visible object once, in order, and end",
    );
    r.ensure(
        read_all(s, &world, 0).await.as_ref() == Some(&seen),
        "cards: reading again gives the same cards",
    );
    r.ensure(
        default_page.is_ok_and(|p| p.cards.iter().all(|c| c.values.is_empty())),
        "cards: nothing is given of the fields that were not asked (fail closed)",
    );
    r
}
