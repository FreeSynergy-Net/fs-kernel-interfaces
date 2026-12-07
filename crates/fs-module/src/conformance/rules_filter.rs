//! The rows W1-W8 and W10 of `where` on `page` (level 3). W9 (bound on examined records) is not here: not decided.
//!
//! Pattern: Template Method (fixed rows; the fixture's [`FilterCase`] supplies askers and filter leaves).

use fs_interfaces::module::Value;
use fs_interfaces::object::ConditionSpec;

use super::cx::{Cx, NOWHERE, Page, page_of};
use crate::FilterCase;

pub(crate) async fn filter(cx: &mut Cx<'_>) {
    let Some(c) = cx.fx.filter() else {
        cx.skip("W1-W8, W10 where on page: filter not declared");
        return;
    };
    no_oracle(cx, &c).await;
    counted_and_same(cx, &c).await;
    refused(cx, &c).await;
}

/// All pages of one asker under one `where`, following the cursors (guarded).
async fn all(
    cx: &Cx<'_>,
    c: &FilterCase,
    owner: bool,
    spec: Option<&ConditionSpec>,
    limit: u32,
) -> capnp::Result<Vec<Page>> {
    let client = if owner { &cx.src } else { &c.asker };
    let (mut pages, mut cursor) = (Vec::new(), Vec::new());
    for _ in 0..1_000 {
        let page = page_of(client, (&c.form, &c.scope), &cursor, limit, spec).await?;
        cursor.clone_from(&page.next);
        pages.push(page);
        if cursor.is_empty() {
            return Ok(pages);
        }
    }
    Err(capnp::Error::failed("the cursor never ends".into()))
}

fn shows(pages: &[Page], id: &str) -> bool {
    pages.iter().flat_map(|p| &p.rows).any(|r| r.id == id)
}

fn join(kind: &str, parts: Vec<ConditionSpec>) -> ConditionSpec {
    let mut spec = ConditionSpec::default();
    spec.kind = kind.into();
    spec.parts = parts;
    spec
}

/// W1 to W3: the whole answer (records, `total`, `estimate`, cursor) never depends on a hidden value.
async fn no_oracle(cx: &mut Cx<'_>, c: &FilterCase) {
    // The setup must be able to tell the values apart, else W1 proves nothing.
    let real = all(cx, c, true, Some(&c.secret_is), 100).await;
    let other = all(cx, c, true, Some(&c.secret_not), 100).await;
    let plain = all(cx, c, false, None, 100).await;
    cx.ensure(
        real.is_ok_and(|p| shows(&p, &c.record))
            && other.is_ok_and(|p| !shows(&p, &c.record))
            && plain.is_ok_and(|p| shows(&p, &c.record)),
        "W1 setup: the owner filters by the field, the second asker sees the record without a filter",
    );
    let not = |s: &ConditionSpec| join("not", vec![s.clone()]);
    for (row, one, two) in [
        ("W1 no oracle", c.secret_is.clone(), c.secret_not.clone()),
        (
            "W2 `not` does not flip",
            not(&c.secret_is),
            not(&c.secret_not),
        ),
    ] {
        for limit in [1, 100] {
            let a = all(cx, c, false, Some(&one), limit).await;
            let b = all(cx, c, false, Some(&two), limit).await;
            let ok = matches!((&a, &b), (Ok(a), Ok(b)) if a == b && !shows(a, &c.record));
            cx.ensure(ok, &format!("{row} (limit {limit})"));
        }
    }
    let both = |kind| join(kind, vec![c.secret_is.clone(), c.visible_is.clone()]);
    let any = all(cx, c, false, Some(&both("any")), 100).await;
    cx.ensure(
        any.is_ok_and(|p| shows(&p, &c.record)),
        "W3 any(hidden, visible) shows the record by the visible part",
    );
    let every = all(cx, c, false, Some(&both("all")), 100).await;
    cx.ensure(
        every.is_ok_and(|p| !shows(&p, &c.record)),
        "W3 all(hidden, visible) never shows it",
    );
}

/// W4 and W7: numbers are of the shown records; an always-`Yes` filter changes nothing for the owner.
async fn counted_and_same(cx: &mut Cx<'_>, c: &FilterCase) {
    for (owner, spec) in [
        (true, &c.always),
        (true, &c.secret_is),
        (false, &c.visible_is),
        // Here the store's count and the shown records differ.
        (false, &c.secret_is),
    ] {
        let ok = all(cx, c, owner, Some(spec), 1).await.is_ok_and(|pages| {
            let shown: u64 = pages.iter().map(|p| p.rows.len() as u64).sum();
            pages.iter().all(|p| {
                (!p.has_total || p.total == shown) && (!p.has_estimate || p.estimate == shown)
            })
        });
        cx.ensure(ok, "W4 total and estimate are of the shown records");
    }
    for limit in [1, 100] {
        let with = all(cx, c, true, Some(&c.always), limit).await;
        let without = all(cx, c, true, None, limit).await;
        cx.ensure(
            matches!((with, without), (Ok(a), Ok(b)) if a == b),
            "W7 an always-Yes filter gives the owner the page without `where`",
        );
    }
}

/// W5, W6, W8, W10: the whole call fails, no record is answered.
async fn refused(cx: &mut Cx<'_>, c: &FilterCase) {
    let mut unknown_kind = c.visible_is.clone();
    unknown_kind.kind = NOWHERE.into();
    let with_arg = |arg: Value| {
        let mut spec = c.visible_is.clone();
        spec.args.push(arg);
        spec
    };
    let mut bad = vec![
        ("W5 unknown leaf kind", unknown_kind.clone()),
        // A part is never ignored, also where the other part alone settles the answer.
        (
            "W5 unknown leaf kind beside a Yes",
            join("any", vec![c.always.clone(), unknown_kind]),
        ),
        ("W5 unknown argument", with_arg(Value::new(NOWHERE, "x"))),
        (
            "W5 about.* from the caller",
            with_arg(Value::new("about.record", &c.record)),
        ),
        ("W10 a rights leaf is no filter leaf", c.borrowed.clone()),
    ];
    match c.visible_is.args.first() {
        Some(first) => bad.push(("W5 doubled argument", with_arg(first.clone()))),
        None => cx.ensure(false, "W5 setup: `visible_is` has an argument"),
    }
    cx.ensure(!c.beyond.is_empty(), "W8 setup: `beyond` is given");
    bad.extend(
        c.beyond
            .iter()
            .map(|s| ("W8 beyond the maximum", s.clone())),
    );
    for (row, spec) in bad {
        let r = page_of(&c.asker, (&c.form, &c.scope), &[], 100, Some(&spec)).await;
        let ok = cx.names(&r, "bad-arguments");
        cx.ensure(ok, row);
    }
    let Some((form, scope)) = &c.unfilterable else {
        cx.skip("W6 never unfiltered: no unfilterable form named");
        return;
    };
    let r = page_of(&cx.src, (form, scope), &[], 100, Some(&c.always)).await;
    let ok = cx.names(&r, "unsupported");
    cx.ensure(ok, "W6 a form that cannot be filtered is `unsupported`");
}
