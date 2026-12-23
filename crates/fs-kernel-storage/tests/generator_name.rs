//! `GeneratorName`: parsed once, refused when malformed; the kit rule catches a parser that lets bad text through.
//!
//! Pattern: Specification (cases of the rules; mutants of the parser).

use fs_kernel_storage::GeneratorName;
use fs_kernel_storage::conformance::generator_rule;
use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::{CheckedName, PROVIDER_NAME_MAX, ProviderName};

#[test]
fn takes_a_program_or_module_key_as_written() {
    for ok in ["capture", "net.example.scanner", "Capture", "a-b_c", "x"] {
        let g = GeneratorName::new(ok).unwrap();
        assert_eq!(g.as_str(), ok);
        assert_eq!(g.to_string(), ok);
        assert_eq!(ok.parse::<GeneratorName>().unwrap(), g);
        assert_eq!(GeneratorName::try_from(ok).unwrap(), g);
    }
}

#[test]
fn refuses_what_is_no_generator_with_the_reason() {
    let long = "x".repeat(PROVIDER_NAME_MAX + 1);
    assert_eq!(GeneratorName::new(""), Err(TypeProblem::Empty));
    assert_eq!(GeneratorName::new(&long), Err(TypeProblem::TooLong));
    for bad in [
        "a/b",
        "a\\b",
        "..",
        "a\0",
        "a\u{7}",
        "a\u{85}",
        "a b",
        "1a",
        "-a",
        "a:b",
        "a\u{202E}",
    ] {
        assert_eq!(
            GeneratorName::new(bad),
            Err(TypeProblem::Character),
            "{bad:?}"
        );
    }
}

#[test]
fn the_kit_rule_passes_the_real_parser() {
    assert_eq!(generator_rule(&|t| GeneratorName::new(t).is_ok()), Ok(()));
}

type Mutant = (&'static str, fn(&str) -> bool);

fn base(t: &str) -> bool {
    ProviderName::parse(t).is_ok()
}

/// Mutants of the parser: the delegating parse plus one thing `ProviderName` refuses, each caught by the rule.
#[test]
fn the_kit_rule_catches_broken_parsers() {
    let mutants: [Mutant; 5] = [
        ("accepts everything", |_| true),
        ("takes the empty text", |t| t.is_empty() || base(t)),
        ("takes a separator", |t| t.contains(['/', '\\']) || base(t)),
        ("takes control characters", |t| {
            t.chars().any(char::is_control) || base(t)
        }),
        ("no length limit", |t| {
            t.len() > PROVIDER_NAME_MAX || base(t)
        }),
    ];
    for (name, accepts) in mutants {
        assert!(generator_rule(&accepts).is_err(), "mutant survived: {name}");
    }
    assert!(
        generator_rule(&|_| false).is_err(),
        "a parser that refuses everything"
    );
}
