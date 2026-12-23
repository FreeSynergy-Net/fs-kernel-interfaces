//! The rule about sensitive places: written only for a recipient with a grant for exactly that tool and place.
//!
//! Pattern: Template method (the rule of one group, several cases through the trait).

use serde_json::Value;

use super::fixture::{ConformanceFixture, SensitiveTool};
use super::rules::{Ended, WHO, keyed, run};
use crate::conformance::cx::Cx;
use crate::fake::FakeGrants;
use crate::serve::output::JsonOutput;
use crate::serve::{
    Access, Connection, ConnectionKey, DenyAll, Grants, PlacePath, Recipient, ToolName,
};

/// What a call wrote, as one text, with the error of the call if it failed.
fn shown(out: JsonOutput<'_>, ended: &Ended) -> String {
    let result = match out.finish() {
        Ok(v) => v.to_string(),
        Err(why) => why,
    };
    match ended {
        Ended::Finished(Some(e)) => format!("{result} {e:?}"),
        _ => result,
    }
}

fn sensitive_run(
    cx: &mut Cx,
    fx: &dyn ConformanceFixture,
    s: &SensitiveTool,
    who: &Connection,
    grants: &dyn Grants,
    tool: &ToolName,
    rule: &str,
) -> Option<String> {
    let schema: Value = match serde_json::from_str(s.spec.output_schema) {
        Ok(v) => v,
        Err(e) => {
            cx.fail(
                &format!("{rule}: setup"),
                &format!("the output schema is no JSON: {e}"),
            );
            return None;
        }
    };
    let mut out = JsonOutput::new(&schema).with_access(Access {
        connection: who,
        grants,
        tool,
    });
    let ended = run(
        cx,
        fx.calls().as_ref(),
        &s.spec,
        who,
        fx.arguments(&s.spec),
        &mut out,
        rule,
    );
    (!matches!(ended, Ended::Panicked)).then(|| shown(out, &ended))
}

/// A sensitive place is written only for a recipient with a grant for exactly that tool and place.
pub(super) fn sensitive(cx: &mut Cx, fx: &dyn ConformanceFixture) {
    let Some(s) = fx.sensitive() else {
        cx.skip("calls: a sensitive place is held back without its grant (the fixture has no sensitive tool)");
        return;
    };
    let rule = "calls: a sensitive place is held back without its grant";
    let (Some(name), Some(place)) = (ToolName::parse(s.spec.name), PlacePath::parse(&s.path))
    else {
        cx.fail(rule, "the sensitive tool has no plain name or place");
        return;
    };
    let (Some(other_tool), Some(other_place)) = (
        ToolName::parse("zzconf.other"),
        PlacePath::parse(&format!("{}x", s.path)),
    ) else {
        cx.fail(rule, "the probe names do not parse");
        return;
    };
    let only = |who: &str, tool: &ToolName, path: &PlacePath| {
        let g = FakeGrants::nobody();
        if let Some(holder) = Recipient::of_key(&ConnectionKey::verified(who)) {
            g.grant(&holder, tool, path);
        }
        g
    };
    let with_grant = only(WHO, &name, &place);
    let shown_with = sensitive_run(
        cx,
        fx,
        &s,
        &keyed(),
        &with_grant,
        &name,
        "calls: a sensitive place is shown with its grant",
    );
    cx.expect(
        shown_with.is_some_and(|t| t.contains(&s.marker)),
        "calls: a sensitive place is shown with its grant",
        || "the marker is not in the result of the tool, so the rules below prove nothing".into(),
    );
    let cases: Vec<(&str, Connection, Box<dyn Grants>)> = vec![
        (
            "no key",
            Connection::keyless(),
            Box::new(only(WHO, &name, &place)),
        ),
        ("a key and no grant", keyed(), Box::new(DenyAll)),
        (
            "a grant of another recipient",
            keyed(),
            Box::new(only("bob@example.org", &name, &place)),
        ),
        (
            "a grant of another tool",
            keyed(),
            Box::new(only(WHO, &other_tool, &place)),
        ),
        (
            "a grant of another place",
            keyed(),
            Box::new(only(WHO, &name, &other_place)),
        ),
    ];
    for (what, who, grants) in &cases {
        let text = sensitive_run(cx, fx, &s, who, grants.as_ref(), &name, rule);
        if let Some(text) = text {
            cx.expect(!text.contains(&s.marker), rule, || {
                format!("{what}: the sensitive text is in the result")
            });
        }
    }
}
