//! Rows of the plain value objects: provider text, budget minimum, money, the shared cap, tool names, arguments.
//!
//! Pattern: Specification test. Each row has a mutant (a naive version) that the row must tell apart.

use std::sync::Arc;
use std::time::Duration;

use fs_kernel_interfaces::module::Value;
use fs_kernel_llm::{
    AccountCap, BudgetCaps, BudgetRefusal, PROVIDER_TEXT_MAX, ProviderText, ToolNames, ToolRefusal,
    TurnBudget, check_arguments, default_wire_rule,
};
use fs_kernel_types::describe::{CommandDescription, FieldDescription};
use fs_kernel_types::types_capnp::CommandKind;
use fs_kernel_types::{BasicRules, BasicType, CheckedName, CommandKey, Measure};

fn euro(amount: &str) -> Measure {
    Measure::from_parts(amount, "iso4217:EUR").expect("euro")
}

fn dollar(amount: &str) -> Measure {
    Measure::from_parts(amount, "iso4217:USD").expect("dollar")
}

#[test]
fn provider_text_is_bounded_and_stripped() {
    let long = "a".repeat(PROVIDER_TEXT_MAX * 2);
    assert_eq!(ProviderText::new(&long).as_str().len(), PROVIDER_TEXT_MAX);
    assert_eq!(ProviderText::new("a\u{0}b\u{7}c\nd\te").as_str(), "abcde");
    assert_eq!(
        ProviderText::new("a\u{202E}b\u{2066}c\u{200F}d").as_str(),
        "abcd"
    );
    for (name, c) in [
        ("zero width space", '\u{200B}'),
        ("zero width non-joiner", '\u{200C}'),
        ("zero width joiner", '\u{200D}'),
        ("word joiner", '\u{2060}'),
        ("byte order mark", '\u{FEFF}'),
    ] {
        assert_eq!(
            ProviderText::new(&format!("a{c}b{c}")).as_str(),
            "ab",
            "{name} must be stripped"
        );
    }
    let multibyte = "é".repeat(PROVIDER_TEXT_MAX);
    assert!(ProviderText::new(&multibyte).as_str().len() <= PROVIDER_TEXT_MAX);
    assert_eq!(
        format!("{:?}", ProviderText::new("secret words")),
        "ProviderText(<12 bytes>)"
    );
}

#[test]
fn the_effective_budget_is_the_minimum_and_an_absent_cap_does_not_raise() {
    let account = BudgetCaps::none()
        .with_output_tokens(900)
        .with_tool_calls(5)
        .with_wall(Duration::from_secs(90))
        .with_money(euro("5"));
    let settings = BudgetCaps::none()
        .with_output_tokens(300)
        .with_money(euro("2"));
    let profile = BudgetCaps::none()
        .with_tool_calls(2)
        .with_wall(Duration::from_secs(30))
        .with_money(euro("3"));
    let got = TurnBudget::effective(&account, &settings, &profile).expect("budget");
    assert_eq!(got.max_output_tokens(), 300);
    assert_eq!(got.max_tool_calls(), 2);
    assert_eq!(got.max_wall(), Duration::from_secs(30));
    assert_eq!(got.money(), Some(&euro("2")));
    let only_account =
        TurnBudget::effective(&account, &BudgetCaps::none(), &BudgetCaps::none()).expect("budget");
    assert_eq!(only_account.max_output_tokens(), 900);
    let nothing = TurnBudget::effective(
        &BudgetCaps::none(),
        &BudgetCaps::none(),
        &BudgetCaps::none(),
    )
    .expect("budget");
    assert_eq!(
        (nothing.max_output_tokens(), nothing.max_tool_calls()),
        (0, 0)
    );
    assert!(nothing.max_wall().is_zero() && nothing.money().is_none());
}

#[test]
fn a_money_cap_in_another_currency_is_refused_never_converted() {
    let mixed = TurnBudget::effective(
        &BudgetCaps::none().with_money(euro("1")),
        &BudgetCaps::none().with_money(dollar("1")),
        &BudgetCaps::none(),
    );
    assert!(mixed.is_err());
    let not_money = Measure::from_parts("5", "ucum:g").expect("grams");
    assert!(
        TurnBudget::effective(
            &BudgetCaps::none().with_money(not_money),
            &BudgetCaps::none(),
            &BudgetCaps::none()
        )
        .is_err()
    );
    // The mutant: comparing only the numbers would call 1 EUR and 0.5 USD "different amounts" and pick one; the checked compare refuses.
    assert!(euro("1").compare(&dollar("1")).is_err());
    assert!(
        euro("1").value > dollar("0.5").value,
        "the naive number comparison would have accepted the mix"
    );
}

#[test]
fn the_shared_cap_is_checked_and_added_atomically() {
    let pool = AccountCap::new(euro("0.005")).expect("cap");
    let amount = euro("0.0033");
    let results: Vec<_> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| Arc::clone(&pool).reserve(&amount)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("thread"))
            .collect()
    });
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    assert!(
        results
            .iter()
            .filter_map(|r| r.as_ref().err())
            .all(|e| *e == BudgetRefusal::DoesNotFit)
    );
    assert!(
        Arc::clone(&pool)
            .reserve(&dollar("0.001"))
            .is_err_and(|e| e == BudgetRefusal::CurrencyMismatch)
    );
    assert!(AccountCap::new(Measure::from_parts("5", "ucum:g").expect("grams")).is_none());
}

#[test]
fn tool_names_are_one_to_one() {
    let key = |t: &str| CommandKey::parse(t).expect("key");
    assert_eq!(default_wire_rule(&key("files.read")), "files_read");
    assert!(
        ToolNames::build(
            &[key("notes.add_it"), key("notes_add.it")],
            &default_wire_rule
        )
        .is_err()
    );
    assert!(ToolNames::build(&[key("files.read"), key("files.read")], &default_wire_rule).is_err());
    assert!(ToolNames::build(&[key("files.read")], &|_| String::new()).is_err());
    let names = ToolNames::build(&[key("files.read"), key("notes.add")], &default_wire_rule)
        .expect("names");
    assert_eq!(names.resolve("notes_add"), Some(&key("notes.add")));
    assert_eq!(names.resolve("notes.add"), None);
}

fn description() -> CommandDescription {
    CommandDescription::new("notes.add", CommandKind::Change, "label")
        .input(FieldDescription::new("title", BasicType::Text).required())
        .input(FieldDescription::new("count", BasicType::Integer))
}

#[test]
fn arguments_are_checked_by_the_record_check_of_the_doors() {
    let rules = BasicRules::standard();
    let args = |list: &[(&str, &str)]| -> Vec<Value> {
        list.iter().map(|(p, t)| Value::new(p, t)).collect()
    };
    let good = check_arguments(
        &rules,
        &description(),
        &args(&[("title", "t"), ("count", "3")]),
    );
    assert_eq!(good.expect("checked").len(), 2);
    let refused = |list: &[(&str, &str)]| {
        check_arguments(&rules, &description(), &args(list)).expect_err("refused")
    };
    assert_eq!(
        refused(&[("title", "t"), ("other", "x")]),
        ToolRefusal::UnknownParam
    );
    assert_eq!(refused(&[("count", "3")]), ToolRefusal::MissingParam);
    assert_eq!(
        refused(&[("title", "t"), ("count", "x")]),
        ToolRefusal::BadValue
    );
    assert_eq!(
        refused(&[("title", "a"), ("title", "b")]),
        ToolRefusal::TooManyValues
    );
    let mut mapped = Value::new("title", "t");
    mapped.text_map = fs_kernel_types::Line::plain(
        <fs_kernel_types::Text as fs_kernel_types::BasicValue>::parse("t").expect("text"),
    );
    assert_eq!(
        check_arguments(&rules, &description(), &[mapped]),
        Err(ToolRefusal::BadValue)
    );
}
