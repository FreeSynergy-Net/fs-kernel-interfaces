//! `rows@1.2.0` appends three optional channels (`pinned`, `pinned-order`, `pinned-label`) to `rows@1.1.0`; a module that omits them
//! stays valid, and the label is the NAME of a text object, never the words.
//!
//! Pattern: Specification (the rule "optional, at most one, nothing else changed" as one function, with mutants that must be caught).

use fs_kernel_interfaces::forms::{
    self, Art, Form, PINNED_CHANNEL, PINNED_LABEL_CHANNEL, PINNED_ORDER_CHANNEL, PinnedLabel,
};
use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::CheckedName;

const PINNED: [(&str, Art); 3] = [
    (PINNED_CHANNEL, Art::Flag),
    (PINNED_ORDER_CHANNEL, Art::Number),
    (PINNED_LABEL_CHANNEL, Art::Text),
];

/// The rule: every pinned channel is optional, at most one value, of its art, and writes nothing. `Err` names the first break.
fn pinned_rule(form: &Form) -> Result<(), String> {
    for (name, art) in PINNED {
        let channel = form.channel(name).ok_or(format!("{name} missing"))?;
        if channel.required {
            return Err(format!("{name} is required"));
        }
        if channel.arts != [art] {
            return Err(format!("{name} has the wrong art"));
        }
        if (channel.count.min, channel.count.max) != (0, Some(1)) {
            return Err(format!("{name} is not 0..1"));
        }
        if channel.writes.is_some() {
            return Err(format!("{name} writes"));
        }
    }
    Ok(())
}

fn shipped() -> Form {
    forms::find_key("rows@1.2.0").unwrap().clone()
}

#[test]
fn three_optional_channels_more_and_nothing_else_changed() {
    let old = forms::find_key("rows@1.1.0").unwrap();
    let new = shipped();
    assert_eq!(new.channels.len(), old.channels.len() + 3);
    assert_eq!(new.channels[..old.channels.len()], old.channels[..]);
    for (name, _) in PINNED {
        assert!(old.channel(name).is_none(), "{name}");
    }
    assert_eq!(pinned_rule(&new), Ok(()));
}

#[test]
fn an_older_minor_stays_valid_without_the_channels() {
    for key in ["rows@1.0.0", "rows@1.1.0"] {
        let form = forms::find_key(key).unwrap();
        for (name, _) in PINNED {
            assert!(form.channel(name).is_none(), "{key} {name}");
        }
    }
    // The whole catalog still parses and the new form is one more line, not a replacement.
    assert!(forms::find_key("rows@1.0.0").is_some() && forms::find_key("rows@1.2.0").is_some());
}

#[test]
fn mutants_of_the_rule_are_caught() {
    let mut required = shipped();
    for channel in &mut required.channels {
        if channel.name == PINNED_CHANNEL {
            channel.required = true;
        }
    }
    assert_eq!(pinned_rule(&required), Err("pinned is required".to_owned()));

    let mut many = shipped();
    for channel in &mut many.channels {
        if channel.name == PINNED_ORDER_CHANNEL {
            channel.count.max = None;
        }
    }
    assert!(pinned_rule(&many).is_err(), "pinned-order 0..n");

    let mut wrong_art = shipped();
    for channel in &mut wrong_art.channels {
        if channel.name == PINNED_LABEL_CHANNEL {
            channel.arts = vec![Art::Flag];
        }
    }
    assert!(pinned_rule(&wrong_art).is_err(), "label as a flag");

    let mut missing = shipped();
    missing.channels.retain(|c| c.name != PINNED_ORDER_CHANNEL);
    assert!(pinned_rule(&missing).is_err(), "channel dropped");
}

#[test]
fn the_label_is_a_text_object_name_and_round_trips() {
    for good in ["mycard.you", "common.pinned", "a.b.c-d"] {
        let label = PinnedLabel::parse(good).unwrap();
        assert_eq!(label.as_str(), good);
        assert_eq!(label.to_string(), good);
        assert_eq!(label.object().as_str(), good);
        assert_eq!(PinnedLabel::parse(label.as_str()), Ok(label));
    }
    for (bad, problem) in [
        ("", TypeProblem::Empty),
        ("You", TypeProblem::Character),
        ("you", TypeProblem::Character),
        ("mycard..you", TypeProblem::Character),
        ("mycard.you now", TypeProblem::Character),
    ] {
        assert_eq!(PinnedLabel::parse(bad), Err(problem), "{bad}");
    }
}
