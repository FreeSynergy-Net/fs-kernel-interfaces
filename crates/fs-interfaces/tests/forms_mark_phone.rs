//! `rows@1.1.0` and `single-record@1.3.0` append the optional channel `mark` (a key of a kind of actor, `MarkKey`); the basic `Phone`
//! fills a text channel as a value kind of its own.

use fs_kernel_interfaces::forms::{self, Art, MARK_CHANNEL, MARK_KEY_MAX, MarkKey};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{BasicType, TypeProblem};

#[test]
fn mark_is_one_optional_channel_more_and_nothing_else_changed() {
    for (before, after) in [
        ("rows@1.0.0", "rows@1.1.0"),
        ("single-record@1.2.0", "single-record@1.3.0"),
    ] {
        let old = forms::find_key(before).unwrap();
        let new = forms::find_key(after).unwrap();
        assert_eq!(new.channels.len(), old.channels.len() + 1, "{after}");
        assert_eq!(new.channels[..old.channels.len()], old.channels[..]);
        assert!(old.channel(MARK_CHANNEL).is_none(), "{before}");
        let mark = new.channel(MARK_CHANNEL).unwrap();
        assert_eq!(mark.arts, [Art::Text], "{after}");
        assert!(!mark.required);
        assert_eq!((mark.count.min, mark.count.max), (0, Some(1)));
        assert_eq!(mark.writes, None, "a mark is shown, never written");
    }
}

#[test]
fn a_mark_is_a_key_and_never_a_free_text_or_a_flag() {
    assert_eq!(MarkKey::ai().as_str(), "core.ai");
    for good in ["core.ai", "core.human", "de.e-v"] {
        let key = MarkKey::parse(good).unwrap();
        assert_eq!((key.as_str(), key.to_string().as_str()), (good, good));
    }
    let long = format!("core.{}", "a".repeat(MARK_KEY_MAX));
    for (bad, problem) in [
        ("", TypeProblem::Empty),
        (long.as_str(), TypeProblem::TooLong),
        ("true", TypeProblem::Character),
        ("ai", TypeProblem::Character),
        ("AI", TypeProblem::Character),
        ("core.AI", TypeProblem::Character),
        ("core.a b", TypeProblem::Character),
        ("core.ai.", TypeProblem::Character),
        ("core.-ai", TypeProblem::Character),
        ("core.a--i", TypeProblem::Character),
    ] {
        assert_eq!(MarkKey::parse(bad), Err(problem), "{bad}");
    }
}

#[test]
fn phone_fills_a_text_channel_as_its_own_basic() {
    assert!(Art::Text.allowed_basics().contains(&BasicType::Phone));
    let fields = forms::find_key("single-record@1.3.0")
        .unwrap()
        .channel("fields")
        .unwrap();
    assert!(fields.accepts_basic(BasicType::Phone));
    for art in [Art::Number, Art::Flag, Art::Time, Art::Reference] {
        assert!(!art.allowed_basics().contains(&BasicType::Phone), "{art:?}");
    }
}
