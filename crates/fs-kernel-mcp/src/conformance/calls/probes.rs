//! The tools the rules ask for: the declared ones and look-alikes that are not declared.
//!
//! Pattern: Test data (every look-alike has words that no declared tool has).

use capnp_compiler::mcpgen::rt::ToolSpec;

use crate::conformance::near::near_misses;

fn leak(words: Vec<String>) -> &'static [&'static str] {
    // Test equipment: a few hundred tiny words per run, leaked on purpose (a `ToolSpec` holds `'static` text).
    let words: Vec<&'static str> = words
        .into_iter()
        .map(|w| &*Box::leak(w.into_boxed_str()))
        .collect();
    Box::leak(words.into_boxed_slice())
}

/// `tool` under another name, with exactly its command words: a program that finds its command by the words alone would run it.
pub(super) fn renamed(tool: &ToolSpec) -> ToolSpec {
    ToolSpec {
        name: "zzconf.renamed",
        title: "zzconf.renamed",
        ..*tool
    }
}

/// Tools that look like `tool` and are not declared: another command word, a word more or less, a word changed by a trick.
/// The name stays as it is, so a call that finds its command by the name alone is caught.
pub(super) fn lookalikes(tool: &ToolSpec, declared: &[ToolSpec]) -> Vec<(String, ToolSpec)> {
    let words: Vec<String> = tool.words.iter().map(|w| (*w).to_owned()).collect();
    let mut all: Vec<(String, Vec<String>)> = vec![
        ("no command word".to_owned(), vec![]),
        (
            "one more word".to_owned(),
            [words.clone(), vec!["zzconf".to_owned()]].concat(),
        ),
        (
            "the words twice".to_owned(),
            [words.clone(), words.clone()].concat(),
        ),
    ];
    if words.len() > 1 {
        all.push((
            "the last word dropped".to_owned(),
            words[..words.len() - 1].to_vec(),
        ));
        all.push((
            "the words reversed".to_owned(),
            words.iter().rev().cloned().collect(),
        ));
    }
    if let Some(first) = words.first() {
        for (what, w) in near_misses(first) {
            all.push((
                format!("first word, {what}"),
                [vec![w], words[1..].to_vec()].concat(),
            ));
        }
    }
    all.retain(|(_, w)| {
        !declared.iter().any(|d| {
            d.words
                .iter()
                .map(|x| (*x).to_owned())
                .eq(w.iter().cloned())
        })
    });
    all.into_iter()
        .map(|(what, w)| {
            (
                what,
                ToolSpec {
                    words: leak(w),
                    ..*tool
                },
            )
        })
        .collect()
}
