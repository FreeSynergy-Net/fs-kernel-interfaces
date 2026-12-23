//! The words of `commands.toml`: one table per place, one row per field. This is the ONLY place that knows the TOML keys of a sheet.
//!
//! Pattern: Adapter (the keys a person writes) over Specification (the rows, applied by [`super::fields::known`]).

use super::fields::{
    Field, counted, expect_word, flag, host_line, known, names, number, owner_need, plain, table,
    tables, text, version, word, words,
};
use toml::Value;

fn choices(v: &Value) -> bool {
    v.as_array().is_some_and(|a| {
        a.iter().all(|c| {
            c.as_table()
                .is_some_and(|t| known(t, CHOICE, "choice").is_ok())
        })
    })
}
fn source(v: &Value) -> bool {
    v.as_table()
        .is_some_and(|t| known(t, PARAM_SOURCE, "source").is_ok())
}

pub(crate) const TOP: &[Field] = &[
    Field("module", true, word),
    Field("contract", true, word),
    Field("contract_version", true, version),
    Field("commands", true, tables),
    Field("scope", false, word),
    Field("form_source_level", false, plain),
    Field("requires", false, plain),
    Field("provides", false, plain),
    Field("owner", false, owner_need),
    Field("kinds", false, tables),
    Field("parents", false, tables),
    Field("vault", false, table),
    // a sheet-only module (served by the shared object host): the oldest host that serves it, `>= 0.2`
    Field("host", false, host_line),
    // the NAME of the rights rule of the whole package (`owner-only`); a sheet only names a rule
    Field("rights", false, word),
];
/// One `[[parents]]` row: the module that owns a parent kind, the exact version of its published catalog and the digest of that file (build time only).
pub(crate) const PARENT: &[Field] = &[
    Field("module", true, word),
    Field("version", true, version),
    Field("digest", true, word),
];
pub(crate) const KIND: &[Field] = &[
    Field("kind", true, word),
    Field("object", false, word),
    Field("names", false, word),
    Field("sets", false, tables),
    Field("absent", false, tables),
    Field("extends", false, words),
    Field("field", false, tables),
    Field("standard", false, word),
    Field("label", false, word),
    Field("rules", false, tables),
    // the OLD command keys of a joined word, `[{ word, key }]`; the primary key stays `<kind>.<word>`
    Field("old_keys", false, tables),
    // per-word facts of the generated words, TIGHTEN-ONLY `[{ word, human_only, expect, ask }]`
    Field("words", false, tables),
];
/// The facts of one generated word of a kind (tighten-only: `human_only` can only be set, `expect` can only say `required`; `ask` = the NAME of the text object of the confirm question).
pub(crate) const WORD_FACT: &[Field] = &[
    Field("word", true, word),
    Field("human_only", false, flag),
    Field("expect", false, word),
    Field("ask", false, word),
];
/// One old command key of a kind: the function `word` it was served for and the old `key` (deprecated by being listed).
pub(crate) const OLD_KEY: &[Field] = &[Field("word", true, word), Field("key", true, word)];
/// One record rule of a kind: the function `word` it guards, `says` = the NAME of the text object that gives the reason, `spec` = the condition as flat `path = text` pairs.
pub(crate) const RULE: &[Field] = &[
    Field("word", true, word),
    Field("says", true, word),
    Field("spec", true, plain),
];
/// One own field of a kind sheet: the same words as `FieldDescription` of fs-kernel-types.
pub(crate) const KIND_FIELD: &[Field] = &[
    Field("name", true, word),
    Field("basic", true, word),
    Field("required", false, flag),
    Field("multiple", false, flag),
    Field("label", true, word),
    Field("target", false, word),
    Field("choices", false, words),
    Field("read_only", false, flag),
    // the records of a reference field with `owned = true` go with their owner (trash, restore, purge)
    Field("owned", false, flag),
    // for a `measure`: the dimension its unit belongs to (a lower kebab name, checked by fs-kernel-types)
    Field("dimension", false, word),
];
pub(crate) const SET: &[Field] = &[Field("set", true, word), Field("version", true, counted)];
pub(crate) const ABSENT: &[Field] = &[Field("function", true, word), Field("reason", true, word)];
pub(crate) const COMMAND: &[Field] = &[
    Field("capability", true, word),
    Field("object", true, word),
    Field("activity", true, word),
    Field("human_only", false, flag),
    Field("seat_only", false, flag),
    Field("reads", false, word),
    Field("access", false, word),
    Field("call", false, text),
    Field("label", false, word),
    Field("question", false, word),
    Field("revert", false, word),
    Field("one_of", false, names),
    Field("help", false, plain),
    Field("params", false, tables),
    Field("import", false, flag),
    Field("expect", false, expect_word),
    // `[{ field, gains }]`: the person field of the record that opens commands to the person it names; empty = sight only
    Field("grants", false, tables),
];
pub(crate) const PARAM: &[Field] = &[
    Field("path", true, word),
    Field("type", false, word),
    Field("required", false, flag),
    Field("min", false, number),
    Field("max", false, number),
    Field("order", false, number),
    Field("choices", false, choices),
    Field("group", false, word),
    Field("label", false, word),
    Field("hint", false, word),
    Field("default", false, plain),
    Field("repeats", false, flag),
    Field("context", false, word),
    Field("source", false, source),
    Field("sees", false, word),
    Field("field", false, word),
    Field("carried", false, flag),
];
const CHOICE: &[Field] = &[Field("value", true, text), Field("label", true, word)];
const PARAM_SOURCE: &[Field] = &[Field("form", true, word), Field("scope", false, text)];
