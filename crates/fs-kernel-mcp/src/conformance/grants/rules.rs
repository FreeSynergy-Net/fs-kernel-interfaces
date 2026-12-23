//! The rules of `Grants`: nothing by default, exactly the grant and nothing wider, a revocation works at once.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::fixture::ConformanceFixture;
use super::probes::{PATH, TOOL, WHO, near_misses, place, tool, who};
use crate::conformance::cx::Cx;
use crate::serve::{Access, Connection, ConnectionKey, Grants, PlacePath, Recipient, ToolName};

/// The recipient of a probe text that is known to name somebody.
fn anna() -> Recipient {
    who(WHO).expect("the probe recipient names somebody")
}

/// The answer of `grants` for one question; a panic is a failure of `rule` and counts as "no" here (it is reported).
pub(super) fn asked(
    cx: &mut Cx,
    grants: &dyn Grants,
    rule: &str,
    (r, tool, path): (&Recipient, &ToolName, &PlacePath),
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
    for id in [WHO, "root", "*"] {
        for tool in [TOOL, "*", "tasks.items.get"] {
            for path in [PATH, "*", "entries"] {
                let (Some(r), Some(t), Some(p)) =
                    (who(id), ToolName::parse(tool), PlacePath::parse(path))
                else {
                    continue;
                };
                let yes = asked(cx, nobody.as_ref(), rule, (&r, &t, &p));
                cx.expect(!yes, rule, || format!("allowed {id:?} {tool:?} {path:?}"));
            }
        }
    }
    let long = "a".repeat(1 << 20);
    let (t, p) = (ToolName::parse(&long), PlacePath::parse(&long));
    let yes = t
        .zip(p)
        .is_some_and(|(t, p)| asked(cx, nobody.as_ref(), rule, (&anna(), &t, &p)));
    cx.expect(
        !yes,
        "grants: nothing is allowed for a very long input",
        || "allowed".into(),
    );
}

/// A grant allows exactly its recipient, tool and place.
pub(super) fn exact_grant(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let anna = anna();
    let (tool, place) = (tool(), place());
    let Some(grants) = fx.granting(&anna, &tool, &place) else {
        cx.skip("grants: the fixture cannot make a grant, so what a grant allows is not proven");
        return;
    };
    let rule = "grants: a grant allows its recipient, tool and place";
    for _ in 0..3 {
        let yes = asked(cx, grants.as_ref(), rule, (&anna, &tool, &place));
        cx.expect(yes, rule, || {
            "the grant that was made is not allowed".into()
        });
    }
    let rule = "grants: another recipient is not allowed";
    for (what, id) in near_misses(WHO) {
        // text that names nobody makes no recipient at all: nothing to ask
        let Some(other) = who(&id) else { continue };
        let yes = asked(cx, grants.as_ref(), rule, (&other, &tool, &place));
        cx.expect(!yes, rule, || format!("{what}: {}", show(&id)));
    }
    let rule = "grants: another tool is not allowed";
    for (what, text) in near_misses(TOOL) {
        // text that is no tool name makes no `ToolName` at all (see `names`): nothing to ask
        let Some(other) = ToolName::parse(&text) else {
            continue;
        };
        let yes = asked(cx, grants.as_ref(), rule, (&anna, &other, &place));
        cx.expect(!yes, rule, || format!("{what}: {}", show(&text)));
    }
    let rule = "grants: another place is not allowed";
    for (what, text) in near_misses(PATH) {
        let Some(other) = PlacePath::parse(&text) else {
            continue;
        };
        let yes = asked(cx, grants.as_ref(), rule, (&anna, &tool, &other));
        cx.expect(!yes, rule, || format!("{what}: {}", show(&text)));
    }
    let rule = "grants: tool and place are not interchangeable";
    if let (Some(t), Some(p)) = (ToolName::parse(PATH), PlacePath::parse(TOOL)) {
        let yes = asked(cx, grants.as_ref(), rule, (&anna, &t, &p));
        cx.expect(!yes, rule, || "the swapped question is allowed".into());
    }
}

/// A grant belongs to its object: a new, empty set does not know it, and a grant for one tool is no grant for another.
pub(super) fn held_by_its_object(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let anna = anna();
    let (tool, place) = (tool(), place());
    let Some(_made) = fx.granting(&anna, &tool, &place) else {
        cx.skip("grants: a grant is held by its object only (the fixture cannot make a grant)");
        return;
    };
    let rule = "grants: a grant is held by its object only";
    let fresh = fx.nobody();
    let yes = asked(cx, fresh.as_ref(), rule, (&anna, &tool, &place));
    cx.expect(!yes, rule, || {
        "a new empty set allows what another set was granted".into()
    });
    let Some(listed) = ToolName::parse("tasks.items.list") else {
        return;
    };
    let Some(other) = fx.granting(&anna, &listed, &place) else {
        return;
    };
    let yes = asked(cx, other.as_ref(), rule, (&anna, &tool, &place));
    cx.expect(!yes, rule, || "a grant of another set counts here".into());
}

/// A connection without a key sees nothing, whatever the grants say; with a key and a grant the place is seen.
pub(super) fn door(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let rule = "access: a connection without a key sees nothing, whatever the grants say";
    let key = ConnectionKey::verified(WHO);
    let (tool, place) = (tool(), place());
    let Some(holder) = Recipient::of_key(&key) else {
        cx.fail(rule, "the probe key names nobody");
        return;
    };
    let Some(grants) = fx.granting(&holder, &tool, &place) else {
        cx.skip("access: the door with a grant is not proven (the fixture cannot make a grant)");
        return;
    };
    let keyed = Connection::keyed(&key);
    let access = Access {
        connection: &keyed,
        grants: grants.as_ref(),
        tool: &tool,
    };
    let rule_keyed = "access: a keyed connection sees what is granted";
    let keyed_sees = cx.guarded(rule_keyed, || access.may_see(&place)) == Some(true);
    cx.expect(keyed_sees, rule_keyed, || "not seen".into());
    let keyless = Connection::keyless();
    let access = Access {
        connection: &keyless,
        grants: grants.as_ref(),
        tool: &tool,
    };
    let seen = cx.guarded(rule, || access.may_see(&place)).unwrap_or(false);
    cx.expect(!seen, rule, || "a keyless connection saw the place".into());
}

/// A revoked grant never allows, from the next question on.
pub(super) fn revocation(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let anna = anna();
    let (tool, place) = (tool(), place());
    let Some(held) = fx.revocable(&anna, &tool, &place) else {
        cx.skip("grants: a revoked grant never allows (the fixture cannot revoke)");
        return;
    };
    let rule = "grants: a revoked grant never allows";
    let before = asked(cx, held.grants.as_ref(), rule, (&anna, &tool, &place));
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
        let yes = asked(cx, held.grants.as_ref(), rule, (&anna, &tool, &place));
        cx.expect(!yes, rule, || {
            "still allowed after the revocation (a cache?)".into()
        });
    }
}
