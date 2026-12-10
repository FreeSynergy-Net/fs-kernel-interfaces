//! Rows T0-T4: the type of the source at `page`. A caller that names none gets what it got before; a service that reads it
//! keys its forms by type and form, and echoes the type that answered.
//!
//! Pattern: Template Method (a fixed list of rows, each one checked against the service of the fixture).

use fs_interfaces::module::{AnsweredType, PageQuery, ServedKey, TargetType};

use super::cx::{Cx, NOWHERE, page_as, served_key};
use crate::fixture_values::DeclaredForm;

/// Rows T0-T4. Without a typed form they are reported as skipped, never as passed; a service that says it reads the type
/// and declares none fails.
pub(crate) async fn source_type(cx: &mut Cx<'_>) {
    let typed: Vec<(ServedKey, DeclaredForm)> = cx
        .fx
        .forms()
        .into_iter()
        .filter_map(|f| Some((served_key(&f)?, f)))
        .collect();
    if typed.is_empty() {
        if cx.fx.reads_source_type() {
            cx.ensure(
                false,
                "T0 source type: a service that reads it declares a form that names its type",
            );
        } else {
            cx.report
                .skipped
                .push("T source type: no declared form names its type".into());
        }
        return;
    }
    let reads = cx.fx.reads_source_type();
    for (at, (key, f)) in typed.iter().enumerate() {
        let first = !typed[..at].iter().any(|(k, _)| k.same_form(key));
        let kind = key.source_type().as_str();
        let rule = |row: &str, t: &str| format!("{row} source type {} of {kind}: {t}", f.key);
        if !first {
            cx.ensure(
                reads,
                &rule("T0", "a second type needs a service that reads it"),
            );
            if !reads {
                continue;
            }
        }
        let named = read(cx, f, Some(key.source_type())).await;
        let Ok(named) = named else {
            cx.ensure(false, &rule("T1", "page answers with the declared type"));
            continue;
        };
        cx.ensure(
            named
                .rows
                .iter()
                .all(|r| !r.id.is_empty() && r.values.iter().all(|(p, _)| f.fields.contains(p))),
            &rule("T1", "only records with the fields of this type"),
        );
        if first {
            let same = read(cx, f, None).await.is_ok_and(|plain| {
                let shown = |p: &super::cx::Page| -> Vec<_> {
                    p.rows
                        .iter()
                        .map(|r| (r.id.clone(), r.values.clone()))
                        .collect()
                };
                shown(&plain) == shown(&named)
            });
            cx.ensure(same, &rule("T2", "naming no type answers the same"));
        }
        cx.ensure(
            echoes(cx, f, key.source_type(), reads, first).await,
            &rule(
                "T4",
                "every page echoes the type that answered, and none if the type is not read",
            ),
        );
    }
    if !reads {
        cx.report
            .skipped
            .push("T3 source type: the service does not read it".into());
        return;
    }
    for (key, f) in &typed {
        // A type nobody has, and every declared type that does not serve this form.
        let others = typed.iter().map(|(k, _)| k.source_type().clone());
        let foreign = TargetType::parse(NOWHERE)
            .into_iter()
            .chain(others.filter(|t| {
                !typed
                    .iter()
                    .any(|(k, _)| k.same_form(key) && k.source_type() == t)
            }));
        for kind in foreign.collect::<Vec<_>>() {
            let refused = read(cx, f, Some(&kind))
                .await
                .is_err_and(|e| e.to_string().contains("form-source-unknown-form"));
            cx.ensure(
                refused,
                &format!(
                    "T3 source type {}: {} is not served and is unknown-form",
                    f.key,
                    kind.as_str()
                ),
            );
        }
    }
}

async fn read(
    cx: &Cx<'_>,
    f: &DeclaredForm,
    kind: Option<&TargetType>,
) -> capnp::Result<super::cx::Page> {
    page_as(&cx.src, (&f.key, &f.scope), &[], 100, None, kind).await
}

/// Row T4. A service that reads the type: every page of a walk with the type named is admitted by the caller's own rule
/// ([`PageQuery::admit`]), and the `first` declared entry never echoes another type to a caller that names none. A service
/// that does not read it echoes nothing.
async fn echoes(
    cx: &Cx<'_>,
    f: &DeclaredForm,
    kind: &TargetType,
    reads: bool,
    first: bool,
) -> bool {
    let asked = (f.key.as_str(), f.scope.as_str());
    let Ok(named) = cx.pages(asked, 1, Some(kind)).await else {
        return false;
    };
    if !reads {
        return named.iter().all(|p| p.answered == AnsweredType::default());
    }
    let caller = PageQuery::default().of_type(kind.clone());
    if named.iter().any(|p| caller.admit(&p.answered).is_err()) {
        return false;
    }
    if !first {
        return true;
    }
    read(cx, f, None).await.is_ok_and(|plain| {
        plain.answered == AnsweredType::default() || caller.admit(&plain.answered).is_ok()
    })
}
