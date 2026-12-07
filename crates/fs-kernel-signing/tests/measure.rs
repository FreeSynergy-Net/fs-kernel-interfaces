//! `Digest::of`: the one place a SHA-256 becomes a `Digest` (feature `measure`).
#![cfg(feature = "measure")]

use fs_kernel_signing::Digest;

#[test]
fn the_known_answers_of_sha_256() {
    // FIPS 180-4 examples: the empty message and "abc".
    assert_eq!(
        Digest::of(b"").as_str(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        Digest::of(b"abc").as_str(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn what_is_measured_is_a_digest_the_door_takes_and_one_byte_changes_it() {
    let measured = Digest::of(b"package bytes");
    assert_eq!(Digest::parse(measured.as_str()), Ok(measured.clone()));
    assert_ne!(Digest::of(b"package bytez"), measured);
}
