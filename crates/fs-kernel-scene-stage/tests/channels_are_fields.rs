//! Pattern: Specification - every channel of `scene@1.0.0` is a field of the vocabulary and the other way round.
//! The rule: field = `scene.` + channel with every `-` read as `.`.

use fs_kernel_interfaces::forms;
use fs_kernel_scene_stage::vocabulary::{FORM, field};

/// Read from the source of the vocabulary, so a new constant cannot be forgotten here.
fn module_fields() -> Vec<&'static str> {
    let source = include_str!("../src/vocabulary.rs");
    let (_, rest) = source.split_once("pub mod field {").expect("mod field");
    let (body, _) = rest.split_once("\n}").expect("end of mod field");
    // Not channels: the prefix, the field the renderer sets and the two signal fields.
    let not_given = [field::PREFIX, field::OF, field::POINT, field::OTHER];
    body.lines()
        .filter(|line| line.trim_start().starts_with("pub const "))
        .map(|line| line.split('"').nth(1).expect("a field name"))
        .filter(|name| !not_given.contains(name))
        .collect()
}

#[test]
fn channels_and_fields_match_both_ways() {
    let form = forms::find_key(FORM).expect("the form is in the catalog");
    let mut from_channels: Vec<String> = form
        .channels
        .iter()
        // `nodes` are the records themselves, `name` is the one plain field.
        .filter(|c| c.name != "nodes" && c.name != "name")
        .map(|c| format!("{}{}", field::PREFIX, c.name.replace('-', ".")))
        .collect();
    let mut fields: Vec<String> = module_fields().iter().map(ToString::to_string).collect();
    from_channels.sort();
    fields.sort();
    assert_eq!(from_channels, fields);
    assert!(fields.iter().all(|f| !f.contains('-')), "{fields:?}");
    assert!(form.channel("name").is_some() && form.channel("nodes").is_some());
}
