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

/// A reader that gives at most `step` bytes per call and is interrupted once.
struct Pieces<'a> {
    left: &'a [u8],
    step: usize,
    interrupted: bool,
}

impl std::io::Read for Pieces<'_> {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        if !self.interrupted {
            self.interrupted = true;
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        let n = self.step.min(self.left.len()).min(into.len());
        into[..n].copy_from_slice(&self.left[..n]);
        self.left = &self.left[n..];
        Ok(n)
    }
}

#[test]
fn a_reader_in_pieces_gives_the_known_answer_over_more_than_one_buffer() {
    // FIPS 180-4: one million times "a" - more than the 64 KiB the reader is asked for at once.
    let million = vec![b'a'; 1_000_000];
    let known = "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0";
    assert_eq!(Digest::of(&million).as_str(), known);
    for step in [1_000_000, 65_536, 7_919] {
        let mut reader = Pieces {
            left: &million,
            step,
            interrupted: false,
        };
        assert_eq!(
            Digest::of_reader(&mut reader).expect("read").as_str(),
            known
        );
    }
    assert_eq!(
        Digest::of_reader(&mut std::io::empty()).expect("read"),
        Digest::of(b"")
    );
}

#[test]
fn a_reader_that_fails_measures_nothing() {
    struct Broken;
    impl std::io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("gone"))
        }
    }
    assert!(Digest::of_reader(&mut Broken).is_err());
}
