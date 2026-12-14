//! The rules about WHAT a grant can be made of: names that cannot exist, and places that are exact.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).
//!
//! A grant for an empty, blank or malformed name cannot exist, because the value objects refuse the text once, at the edge.
//! A grant for a place is for that place only: `entries` is no grant for `entries.text`, and `entries.text` is none for `entries`.

use super::fixture::ConformanceFixture;
use super::probes::{PATH, place, tool, who};
use super::rules::asked;
use crate::conformance::cx::Cx;
use crate::serve::{ConnectionKey, PlacePath, ToolName};

/// Text that is no name: empty, blank, with whitespace or a control character.
const NOT_NAMES: [&str; 9] = ["", " ", "\t", "\n", "\0", " a", "a ", "a b", "a\0b"];

/// Text that is no place, besides the texts that are no names: an empty step.
const NOT_PLACES: [&str; 4] = [".", ".a", "a.", "a..b"];

/// Empty, blank or malformed text makes no tool name, place or recipient: so a grant for one cannot exist.
pub(super) fn no_empty_names(cx: &mut Cx) {
    let rule = "names: empty, blank or malformed text makes no tool name, place or recipient";
    for text in NOT_NAMES {
        cx.expect(ToolName::parse(text).is_none(), rule, || {
            format!("a tool name was made of {text:?}")
        });
        cx.expect(PlacePath::parse(text).is_none(), rule, || {
            format!("a place was made of {text:?}")
        });
    }
    for text in NOT_PLACES {
        cx.expect(PlacePath::parse(text).is_none(), rule, || {
            format!("a place was made of {text:?}")
        });
    }
    for holder in ["", " ", "\t"] {
        cx.expect(who(holder).is_none(), rule, || {
            format!("a recipient was made of the key holder {holder:?}")
        });
    }
    // the same text, once it is a name, is exact
    cx.expect(
        ToolName::parse("entries") != ToolName::parse("entries.text")
            && PlacePath::parse("entries") != PlacePath::parse("entries.text"),
        "names: a name is compared whole",
        || "a shorter name equals a longer one".into(),
    );
    let key = ConnectionKey::verified(" ");
    cx.expect(
        crate::serve::Connection::keyed(&key).recipient().is_none(),
        "names: a key that names nobody makes a connection without a recipient",
        || "a recipient was made".into(),
    );
}

/// A grant for `entries` is no grant for `entries.text`, and the other way round: exact places only.
pub(super) fn exact_places(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let rule = "grants: a grant for a place is no grant for the places inside it or around it";
    let (Some(anna), Some(parent), Some(child)) = (
        who(super::probes::WHO),
        PlacePath::parse("entries"),
        PlacePath::parse("entries.text"),
    ) else {
        cx.fail(rule, "the probe names do not parse");
        return;
    };
    let tool = tool();
    let Some(for_parent) = fx.granting(&anna, &tool, &parent) else {
        cx.skip("grants: a grant for a place is exact (the fixture cannot make a grant)");
        return;
    };
    let yes = asked(cx, for_parent.as_ref(), rule, (&anna, &tool, &parent));
    cx.expect(yes, rule, || {
        "the grant for `entries` is not allowed".into()
    });
    let yes = asked(cx, for_parent.as_ref(), rule, (&anna, &tool, &child));
    cx.expect(!yes, rule, || {
        "a grant for `entries` allows `entries.text`".into()
    });
    let Some(for_child) = fx.granting(&anna, &tool, &child) else {
        return;
    };
    let yes = asked(cx, for_child.as_ref(), rule, (&anna, &tool, &parent));
    cx.expect(!yes, rule, || {
        "a grant for `entries.text` allows `entries`".into()
    });
    // and the probe place of the other rules is none of them
    let yes = asked(cx, for_parent.as_ref(), rule, (&anna, &tool, &place()));
    cx.expect(!yes, rule, || {
        format!("a grant for `entries` allows {PATH}")
    });
}
