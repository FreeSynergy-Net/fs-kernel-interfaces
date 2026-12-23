//! The kit row "writer -> reader": a catalog with EVERY optional key set is written by `to_json` and read back by `parse` to the same value, and the writer gives the sample again.
//!
//! Pattern: Round trip (one type for writer and readers).

use fs_kernel_module::{CallerLimit, ModuleCatalog};
use serde_json::Value;

const SAMPLE: &str = include_str!("data/catalog-sample.json");

fn keys(value: &Value, out: &mut std::collections::BTreeSet<String>, at: &str) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                let here = if k.chars().all(char::is_alphanumeric) || k.contains('_') {
                    format!("{at}.{k}")
                } else {
                    format!("{at}.*")
                };
                out.insert(here.clone());
                keys(v, out, &here);
            }
        }
        Value::Array(list) => list.iter().for_each(|v| keys(v, out, at)),
        _ => {}
    }
}

#[test]
fn the_sample_sets_every_optional_key_of_every_level() {
    let mut found = std::collections::BTreeSet::new();
    keys(&serde_json::from_str(SAMPLE).unwrap(), &mut found, "");
    for key in [
        ".catalog_version",
        ".generated",
        ".version",
        ".scope",
        ".form_source_level",
        ".host",
        ".requires",
        ".provides",
        ".owner",
        ".rights",
        ".vault",
        ".parents",
        ".projections",
        ".commands",
        ".kinds",
        ".commands.access",
        ".commands.human_only",
        ".commands.seat_only",
        ".commands.reads",
        ".commands.call",
        ".commands.label",
        ".commands.question",
        ".commands.revert",
        ".commands.one_of",
        ".commands.help",
        ".commands.params",
        ".commands.import",
        ".commands.expect",
        ".commands.blob",
        ".commands.grants",
        ".commands.grants.field",
        ".commands.grants.gains",
        ".commands.params.type",
        ".commands.params.required",
        ".commands.params.min",
        ".commands.params.max",
        ".commands.params.order",
        ".commands.params.choices",
        ".commands.params.group",
        ".commands.params.label",
        ".commands.params.hint",
        ".commands.params.default",
        ".commands.params.repeats",
        ".commands.params.context",
        ".commands.params.source",
        ".commands.params.sees",
        ".commands.params.field",
        ".kinds.object",
        ".kinds.names",
        ".kinds.sets",
        ".kinds.absent",
        ".kinds.extends",
        ".kinds.fields",
        ".kinds.standard",
        ".kinds.label",
        ".kinds.rules",
        ".kinds.old_keys",
        ".kinds.words",
        ".kinds.ai_access",
        ".kinds.forms",
        ".kinds.sees",
        ".kinds.owned",
        ".kinds.fields.required",
        ".kinds.fields.multiple",
        ".kinds.fields.target",
        ".kinds.fields.choices",
        ".kinds.fields.read_only",
        ".kinds.fields.dimension",
        ".kinds.fields.max_parts",
        ".kinds.fields.max_languages",
        ".kinds.fields.max_value_bytes",
        ".kinds.fields.max_total_bytes",
        ".kinds.fields.secret",
        ".sees_limits",
        ".sees_limits.hops",
        ".sees_limits.scan",
    ] {
        assert!(found.contains(key), "the sample leaves `{key}` unset");
    }
}

#[test]
fn the_writer_gives_the_sample_and_the_reader_takes_it_back() {
    let read = ModuleCatalog::parse(SAMPLE).expect("the sample is a catalog");
    let written = read.to_json();
    let again = ModuleCatalog::parse(&written).expect("the written text is a catalog");
    assert_eq!(read, again, "writer -> reader");
    let sample: Value = serde_json::from_str(SAMPLE).unwrap();
    assert_eq!(read.to_value(), sample, "the writer reproduces the sample");
}

#[test]
fn the_two_wire_booleans_are_one_caller_limit() {
    let c = ModuleCatalog::parse(SAMPLE).unwrap();
    let limits: Vec<_> = c.commands.iter().map(|c| c.limit).collect();
    assert_eq!(
        limits,
        [
            Some(CallerLimit::HumanOnly),
            Some(CallerLimit::SeatOnly),
            None
        ]
    );
    let declared = c.declared_commands(|_| fs_kernel_module::CommandKind::Record);
    assert_eq!(
        declared
            .iter()
            .map(|c| (c.human_only, c.seat_only))
            .collect::<Vec<_>>(),
        [(true, false), (false, true), (false, false)]
    );
}

#[test]
fn a_catalog_without_commands_is_valid_and_writes_an_empty_list() {
    let text = r#"{ "catalog_version": "1.0.0", "module": "demo", "contract": "module_v1", "contract_version": "0.9.0", "commands": [] }"#;
    let c = ModuleCatalog::parse(text).unwrap();
    assert!(c.commands.is_empty() && c.kinds.is_empty());
    assert_eq!(c.to_value()["commands"], serde_json::json!([]));
}

#[test]
fn parsing_never_interprets_call() {
    for call in [
        "FormSource.invoke",
        "rm -rf /",
        "$(touch /nonexistent/never)",
        "",
        "{ \"a\": 1 }",
    ] {
        let mut sample: Value = serde_json::from_str(SAMPLE).unwrap();
        sample["commands"][0]["call"] = call.into();
        let c = ModuleCatalog::parse(&sample.to_string()).unwrap();
        // kept as written, written back as written, and carried by nothing else
        assert_eq!(
            c.commands[0]
                .call
                .as_ref()
                .map(fs_kernel_module::CallText::as_str),
            Some(call)
        );
        assert_eq!(c.to_value()["commands"][0]["call"], call);
    }
}
