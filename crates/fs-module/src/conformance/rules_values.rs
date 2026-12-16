//! Rule 22 of `module_v1`: values in the form of the standard (`description`, `color`, `estimated`, `column-limit`, `priority`, `state`, `time-zone`, `assignee`, `mark`, and the module's own).
//!
//! Pattern: Template Method (a fixed rule; the fixture says which field of which form carries which value, the check is a [`super::value_checks::ValueCheck`]).

use super::cx::Cx;
use super::pinned_rows::unpinned_with_pinned_channels;
use super::value_checks;

/// Rule 22: every value read at a declared value field is in standard form. A word no check answers to fails (closed).
pub(crate) async fn standard_values(cx: &mut Cx<'_>) {
    let fields = cx.fx.value_fields();
    if fields.is_empty() {
        return cx.skip("22 standard values (the fixture has no value fields)");
    }
    let (checks, faults) = value_checks::registry(cx.fx.value_checks());
    for fault in faults {
        cx.ensure(
            false,
            &format!("22 every value check of the fixture has a free word ({fault})"),
        );
    }
    let forms = cx.forms();
    let mut pinned_forms: Vec<String> = Vec::new();
    for v in fields {
        if v.check == "pinned-label" && !pinned_forms.contains(&v.form) {
            pinned_forms.push(v.form.clone());
        }
        let Some(check) = checks.get(&v.check) else {
            cx.ensure(
                false,
                &format!("22 {} names a value check that exists: {}", v.path, v.check),
            );
            continue;
        };
        let scope = forms
            .iter()
            .find(|f| f.key == v.form)
            .map(|f| f.scope.clone())
            .unwrap_or_default();
        let rows = cx.walk(&v.form, &scope, 100).await.unwrap_or_default();
        // One value per card, except where the check repeats (the people at a card): a second value elsewhere is wrong.
        let once = check.repeats()
            || rows
                .iter()
                .all(|r| r.values.iter().filter(|(p, _)| p == &v.path).count() <= 1);
        let values: Vec<&str> = rows
            .iter()
            .flat_map(|r| &r.values)
            .filter(|(p, _)| p == &v.path)
            .map(|(_, t)| t.as_str())
            .collect();
        cx.ensure(
            !values.is_empty() && values.iter().all(|t| check.holds(t)),
            &format!(
                "22 {} has a value and every value is a {} in the form of the standard",
                v.path, v.check
            ),
        );
        cx.ensure(
            once,
            &format!(
                "22 {} has at most one value per card (only a check that says so repeats)",
                v.path
            ),
        );
    }
    for form in pinned_forms {
        let scope = forms
            .iter()
            .find(|f| f.key == form)
            .map(|f| f.scope.clone())
            .unwrap_or_default();
        let rows = cx.walk(&form, &scope, 100).await.unwrap_or_default();
        for row in &rows {
            let stray = unpinned_with_pinned_channels(&row.values);
            cx.ensure(
                stray.is_empty(),
                &format!(
                    "22 {form} row {} carries {stray:?} only where `pinned` is true",
                    row.id
                ),
            );
        }
    }
}
