//! The two checked names and the status: checked once.

use fs_kernel_decision::{DOTTED_NAME_MAX, NeedKey, ReasonCode, Status};
use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{CheckedName, check_name};

fn rules<N: CheckedName>() {
    let longest = "a".repeat(DOTTED_NAME_MAX);
    let too_long = "a".repeat(DOTTED_NAME_MAX + 1);
    let good = ["a", "no-rule", "ballots.closed", "a1.b-2.c", &longest];
    let bad = [
        (too_long.as_str(), TypeProblem::TooLong),
        ("No-rule", TypeProblem::Character),
        ("noRule", TypeProblem::Character),
        ("no rule", TypeProblem::Character),
        ("no_rule", TypeProblem::Character),
        ("1a", TypeProblem::Character),
        ("-a", TypeProblem::Character),
        ("a.1", TypeProblem::Character),
        (".a", TypeProblem::Character),
        ("a.", TypeProblem::Character),
        ("a..b", TypeProblem::Character),
        ("a--b", TypeProblem::Character),
        ("a-", TypeProblem::Character),
        ("a-.b", TypeProblem::Character),
        ("a.-b", TypeProblem::Character),
        ("ä", TypeProblem::Character),
    ];
    assert_eq!(check_name::<N>(&good, &bad), []);
}

#[test]
fn a_reason_code_is_a_dotted_lower_case_word() {
    rules::<ReasonCode>();
}

#[test]
fn a_need_key_is_a_dotted_lower_case_word() {
    rules::<NeedKey>();
}

#[test]
fn a_status_is_400_to_599() {
    for code in [400, 403, 503, 599] {
        let status = Status::new(code).expect("in range");
        assert_eq!(status.code(), code);
        assert_eq!(status.to_string(), code.to_string());
    }
    for code in [0, 200, 399, 600] {
        assert_eq!(Status::new(code), Err(TypeProblem::OutOfRange));
    }
}

const CODE: ReasonCode = ReasonCode::fixed("not-the-owner");
const NEED: NeedKey = NeedKey::fixed("holder.confirm");
const STATUS: Status = Status::fixed(403);

#[test]
fn a_constant_is_the_same_value_as_a_parsed_one() {
    assert_eq!(ReasonCode::parse("not-the-owner"), Ok(CODE));
    assert_eq!(NeedKey::parse("holder.confirm"), Ok(NEED));
    assert_eq!(Status::new(403), Ok(STATUS));
}

#[test]
#[should_panic(expected = "not a dotted lower-case word")]
fn a_bad_fixed_code_panics() {
    let _ = ReasonCode::fixed("No rule.");
}

#[test]
#[should_panic(expected = "not a dotted lower-case word")]
fn a_bad_fixed_key_panics() {
    let _ = NeedKey::fixed("a-");
}

#[test]
#[should_panic(expected = "not a status of a refusal")]
fn a_bad_fixed_status_panics() {
    let _ = Status::fixed(200);
}
