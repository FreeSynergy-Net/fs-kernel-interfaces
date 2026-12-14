//! The rules of `Grants`: nothing by default, exactly the grant and nothing wider, a revocation works at once.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::fixture::ConformanceFixture;
use super::probes::{PATH, TOOL, WHO, near_misses};
use crate::conformance::cx::Cx;
use crate::serve::{Access, Connection, ConnectionKey, Grants, Recipient};

fn who(id: &str) -> Recipient {
    Recipient::of_key(&ConnectionKey::verified(id))
}

/// The answer of `grants` for one question; a panic is a failure of `rule` and counts as "no" here (it is reported).
fn asked(
    cx: &mut Cx,
    grants: &dyn Grants,
    rule: &str,
    (r, tool, path): (&Recipient, &str, &str),
) -> bool {
    cx.guarded(rule, || grants.allows(r, tool, path))
        .unwrap_or(false)
}

fn show(text: &str) -> String {
    let mut shown: String = text.chars().take(24).collect();
    if text.chars().count() > 24 {
        shown.push_str("...");
    }
    format!("{shown:?} ({} bytes)", text.len())
}

/// Nothing is allowed by default, whatever is asked.
pub(super) fn nothing_by_default(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let rule = "grants: nothing is allowed by default";
    let nobody = fx.nobody();
    for id in [WHO, "", "root", "*"] {
        for tool in [TOOL, "", "*", "tasks.items.get"] {
            for path in [PATH, "", "*", "entries"] {
                let r = who(id);
                let yes = asked(cx, nobody.as_ref(), rule, (&r, tool, path));
                cx.expect(!yes, rule, || format!("allowed {id:?} {tool:?} {path:?}"));
            }
        }
    }
    let long = "a".repeat(1 << 20);
    let yes = asked(cx, nobody.as_ref(), rule, (&who(WHO), &long, &long));
    cx.expect(
        !yes,
        "grants: nothing is allowed for a very long input",
        || "allowed".into(),
    );
}

/// A grant allows exactly its recipient, tool and place.
pub(super) fn exact_grant(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let anna = who(WHO);
    let Some(grants) = fx.granting(&anna, TOOL, PATH) else {
        cx.skip("grants: the fixture cannot make a grant, so what a grant allows is not proven");
        return;
    };
    let rule = "grants: a grant allows its recipient, tool and place";
    for _ in 0..3 {
        let yes = asked(cx, grants.as_ref(), rule, (&anna, TOOL, PATH));
        cx.expect(yes, rule, || {
            "the grant that was made is not allowed".into()
        });
    }
    let rule = "grants: another recipient is not allowed";
    for (what, id) in near_misses(WHO) {
        let yes = asked(cx, grants.as_ref(), rule, (&who(&id), TOOL, PATH));
        cx.expect(!yes, rule, || format!("{what}: {}", show(&id)));
    }
    let rule = "grants: another tool is not allowed";
    for (what, tool) in near_misses(TOOL) {
        let yes = asked(cx, grants.as_ref(), rule, (&anna, &tool, PATH));
        cx.expect(!yes, rule, || format!("{what}: {}", show(&tool)));
    }
    let rule = "grants: another place is not allowed";
    for (what, path) in near_misses(PATH) {
        let yes = asked(cx, grants.as_ref(), rule, (&anna, TOOL, &path));
        cx.expect(!yes, rule, || format!("{what}: {}", show(&path)));
    }
    let rule = "grants: tool and place are not interchangeable";
    let yes = asked(cx, grants.as_ref(), rule, (&anna, PATH, TOOL));
    cx.expect(!yes, rule, || "the swapped question is allowed".into());
    let rule = "grants: an empty tool or place is never allowed";
    for (tool, path) in [("", PATH), (TOOL, ""), ("", "")] {
        let yes = asked(cx, grants.as_ref(), rule, (&anna, tool, path));
        cx.expect(!yes, rule, || format!("allowed {tool:?} {path:?}"));
    }
    cx.skip("grants: whether a grant for a place also covers the places inside it is not part of the contract");
    cx.skip("grants: a grant made for an empty tool, empty place or an empty recipient is not part of the contract");
}

/// A grant belongs to its object: a new, empty set does not know it, and a grant for one tool is no grant for another.
pub(super) fn held_by_its_object(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let anna = who(WHO);
    let Some(_made) = fx.granting(&anna, TOOL, PATH) else {
        cx.skip("grants: a grant is held by its object only (the fixture cannot make a grant)");
        return;
    };
    let rule = "grants: a grant is held by its object only";
    let fresh = fx.nobody();
    let yes = asked(cx, fresh.as_ref(), rule, (&anna, TOOL, PATH));
    cx.expect(!yes, rule, || {
        "a new empty set allows what another set was granted".into()
    });
    let Some(other) = fx.granting(&anna, "tasks.items.list", PATH) else {
        return;
    };
    let yes = asked(cx, other.as_ref(), rule, (&anna, TOOL, PATH));
    cx.expect(!yes, rule, || "a grant of another set counts here".into());
}

/// A connection without a key sees nothing, whatever the grants say; with a key and a grant the place is seen.
pub(super) fn door(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let rule = "access: a connection without a key sees nothing, whatever the grants say";
    let key = ConnectionKey::verified(WHO);
    let Some(grants) = fx.granting(&Recipient::of_key(&key), TOOL, PATH) else {
        cx.skip("access: the door with a grant is not proven (the fixture cannot make a grant)");
        return;
    };
    let keyed = Connection::keyed(&key);
    let access = Access {
        connection: &keyed,
        grants: grants.as_ref(),
        tool: TOOL,
    };
    let rule_keyed = "access: a keyed connection sees what is granted";
    let keyed_sees = cx.guarded(rule_keyed, || access.may_see(PATH)) == Some(true);
    cx.expect(keyed_sees, rule_keyed, || "not seen".into());
    let keyless = Connection::keyless();
    let access = Access {
        connection: &keyless,
        grants: grants.as_ref(),
        tool: TOOL,
    };
    let seen = cx.guarded(rule, || access.may_see(PATH)).unwrap_or(false);
    cx.expect(!seen, rule, || "a keyless connection saw the place".into());
}

/// A revoked grant never allows, from the next question on.
pub(super) fn revocation(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let anna = who(WHO);
    let Some(held) = fx.revocable(&anna, TOOL, PATH) else {
        cx.skip("grants: a revoked grant never allows (the fixture cannot revoke)");
        return;
    };
    let rule = "grants: a revoked grant never allows";
    let before = asked(cx, held.grants.as_ref(), rule, (&anna, TOOL, PATH));
    cx.expect(
        before,
        "grants: a grant that can be revoked allows before it is revoked",
        || "not allowed".into(),
    );
    let moved = cx.guarded(rule, || (held.revoke)());
    let Some(moved) = moved else { return };
    if !cx.hook(rule, moved) {
        return;
    }
    for _ in 0..3 {
        let yes = asked(cx, held.grants.as_ref(), rule, (&anna, TOOL, PATH));
        cx.expect(!yes, rule, || {
            "still allowed after the revocation (a cache?)".into()
        });
    }
}
