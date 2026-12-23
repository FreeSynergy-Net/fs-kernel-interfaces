//! The fields a grant may name, for the JSON catalog: the own fields of the kind and the inherited ones, as the sheet reader resolves them.
//!
//! Pattern: Repository (the parents come from the same document first, then from the kinds fs-kernel-types publishes) + Specification
//! (the one list of facts both readers feed into `check_grants`: the JSON path may not see fewer fields than the sheet path).

use super::grants::FieldFact;
use super::kind::CatalogKind;
use fs_kernel_types::describe::{BaseKinds, PublishedKinds};
use fs_kernel_types::{CheckedName, KindName};

/// The facts of every field of the kind named `object` in `kinds`: its own `fields` first, then the fields of each parent in `extends`
/// (a parent that is a kind of the document is read there, any other from [`BaseKinds`]), a name once. `None` when the document holds no
/// kind of that name.
pub(crate) fn resolved_facts<'a>(
    kinds: &'a [CatalogKind],
    object: &str,
) -> Option<Vec<FieldFact<'a>>> {
    let kind = kinds
        .iter()
        .find(|k| k.object.as_ref().is_some_and(|o| o.as_str() == object))?;
    let mut out = Vec::new();
    collect(kinds, kind, &mut Vec::new(), &mut out);
    Some(out)
}

fn collect<'a>(
    kinds: &'a [CatalogKind],
    kind: &'a CatalogKind,
    walked: &mut Vec<&'a str>,
    out: &mut Vec<FieldFact<'a>>,
) {
    let me = kind.object.as_ref().map_or("", |o| o.as_str());
    if walked.contains(&me) {
        return;
    }
    walked.push(me);
    let mut push = |fact: FieldFact<'a>| {
        if !out.iter().any(|f| f.name == fact.name) {
            out.push(fact);
        }
    };
    for f in &kind.fields {
        push(FieldFact {
            name: f.name.as_str(),
            basic: f.basic,
            target: f.target.as_ref().map_or("", |t| t.as_str()),
        });
    }
    for parent in &kind.extends {
        let local = kinds.iter().find(|k| k.object.as_ref() == Some(parent));
        if let Some(up) = local {
            let mut inherited = Vec::new();
            collect(kinds, up, walked, &mut inherited);
            inherited.into_iter().for_each(&mut push);
        } else if let Some(up) = published(parent) {
            for f in &up.fields {
                push(FieldFact {
                    name: &f.name,
                    basic: f.basic,
                    target: &f.target,
                });
            }
        }
    }
}

fn published(name: &KindName) -> Option<&'static fs_kernel_types::TypeDescription> {
    let base: &'static BaseKinds = &BaseKinds;
    base.kind(name)
}
