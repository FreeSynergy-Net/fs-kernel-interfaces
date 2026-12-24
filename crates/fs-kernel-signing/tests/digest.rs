//! The edges of `Digest::parse`: 64 hex digits, the fold to lower case, the cut of space around them, and an error
//! message that never repeats more than 80 bytes of the refused text.

use fs_kernel_signing::Digest;

const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn a_digest_is_64_hex_digits_folded_to_lower_case() {
    assert_eq!(Digest::parse(HEX).expect("hex").as_str(), HEX);
    let upper = HEX.to_uppercase();
    assert_eq!(Digest::parse(&upper).expect("upper case").as_str(), HEX);
    assert_eq!(Digest::parse(HEX).expect("hex").to_string(), HEX);
}

#[test]
fn a_digest_refuses_every_other_shape() {
    let short = &HEX[..63];
    let long = format!("{HEX}0");
    let non_hex = format!("g{}", &HEX[1..]);
    let inside = format!("{} {}", &HEX[..32], &HEX[33..]);
    let non_ascii = format!("é{}", &HEX[2..]);
    for bad in [
        "",
        short,
        long.as_str(),
        non_hex.as_str(),
        inside.as_str(),
        non_ascii.as_str(),
    ] {
        assert!(Digest::parse(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn a_digest_cuts_whitespace_around_the_digits_only() {
    let around = format!("  {HEX}\n");
    assert_eq!(Digest::parse(&around).expect("trimmed").as_str(), HEX);
}

#[test]
fn the_message_of_a_refused_digest_shows_at_most_80_bytes_escaped() {
    let long = "x".repeat(10_000);
    let error = Digest::parse(&long).expect_err("not hex");
    assert!(error.0.len() < 150, "{}", error.0.len());
    assert!(error.0.contains(&"x".repeat(80)));
    assert!(!error.0.contains(&"x".repeat(81)));
    assert!(error.0.ends_with('…'));

    let control = Digest::parse("a\u{1b}[31m\0b").expect_err("not hex");
    assert!(
        !control.0.contains('\u{1b}') && !control.0.contains('\0'),
        "{}",
        control.0
    );
    assert!(control.0.contains("\\u{1b}"), "{}", control.0);

    // a cut inside a multi-byte character moves back to the character before
    let wide = "é".repeat(100);
    let cut = Digest::parse(&wide).expect_err("not hex");
    assert!(
        cut.0.contains(&"é".repeat(40)) && !cut.0.contains(&"é".repeat(41)),
        "{}",
        cut.0
    );
}
