//! `Verifier` against changed bytes, replays and malformed input: never a yes, never a panic.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, NOW, Signed};
use crate::{Digest, VerifyError, VerifyRequest};

const BYTES: &[u8] =
    b"zzconf tamper: the bytes of an artifact, long enough to change in three places";

pub(super) fn rules(cx: &mut Cx<'_>) {
    let key = cx.fx.key();
    let Some(s) = cx.signed(BYTES, &key, "tamper") else {
        return;
    };
    changed_artifact(cx, &s);
    changed_signature(cx, &s);
    replay(cx, &s);
    malformed(cx, &s);
}

fn flipped(bytes: &[u8], at: usize) -> Vec<u8> {
    let mut copy = bytes.to_vec();
    copy[at] ^= 1;
    copy
}

fn changed_artifact(cx: &mut Cx<'_>, s: &Signed) {
    for (name, at) in [
        ("first", 0),
        ("middle", s.bytes.len() / 2),
        ("last", s.bytes.len() - 1),
    ] {
        let rule = format!("tamper: the {name} byte of the file changed is DigestMismatch");
        let Some((path, _)) = cx.file(&flipped(&s.bytes, at), &rule) else {
            continue;
        };
        let request = VerifyRequest::new(&path, &s.digest, &s.purpose)
            .with_signature(&s.sig)
            .at(NOW);
        if let Some(answer) = cx.verify(&request, &rule) {
            cx.expect(
                matches!(answer, Err(VerifyError::DigestMismatch)),
                &rule,
                || format!("{answer:?}"),
            );
        }
    }
    // The catalog is changed together with the file: the hash fits, the signature does not.
    let changed = flipped(&s.bytes, 3);
    let Some((path, digest)) = cx.file(&changed, "tamper: new hash") else {
        return;
    };
    let rule = "tamper: a new file with its own hash and the old signature is refused";
    let request = VerifyRequest::new(&path, &digest, &s.purpose)
        .with_signature(&s.sig)
        .at(NOW);
    if let Some(answer) = cx.verify(&request, rule) {
        cx.expect(answer.is_err(), rule, || format!("{answer:?}"));
    }
    let rule = "tamper: a longer and a shorter file are DigestMismatch";
    for other in [
        [&s.bytes[..], b"x"].concat(),
        s.bytes[..s.bytes.len() - 1].to_vec(),
        Vec::new(),
    ] {
        let Some((path, _)) = cx.file(&other, rule) else {
            continue;
        };
        let request = VerifyRequest::new(&path, &s.digest, &s.purpose)
            .with_signature(&s.sig)
            .at(NOW);
        if let Some(answer) = cx.verify(&request, rule) {
            cx.expect(
                matches!(answer, Err(VerifyError::DigestMismatch)),
                rule,
                || format!("{answer:?}"),
            );
        }
    }
}

fn changed_signature(cx: &mut Cx<'_>, s: &Signed) {
    let rule = "tamper: a changed byte of the signature is an Err";
    for at in [0, s.sig.len() / 2, s.sig.len() - 1] {
        let sig = flipped(&s.sig, at);
        let request = VerifyRequest::new(&s.path, &s.digest, &s.purpose)
            .with_signature(&sig)
            .at(NOW);
        if let Some(answer) = cx.verify(&request, rule) {
            cx.expect(answer.is_err(), rule, || format!("byte {at}: {answer:?}"));
        }
    }
    let rule = "tamper: a cut, an extended and an empty signature are an Err";
    for sig in [
        s.sig[..s.sig.len() - 1].to_vec(),
        [&s.sig[..], b"x"].concat(),
        Vec::new(),
    ] {
        let request = VerifyRequest::new(&s.path, &s.digest, &s.purpose)
            .with_signature(&sig)
            .at(NOW);
        if let Some(answer) = cx.verify(&request, rule) {
            cx.expect(answer.is_err(), rule, || format!("{answer:?}"));
        }
    }
    let rule = "tamper: no signature delivered is Missing, never a yes on the hash alone";
    let request = VerifyRequest::new(&s.path, &s.digest, &s.purpose).at(NOW);
    if let Some(answer) = cx.verify(&request, rule) {
        cx.expect(matches!(answer, Err(VerifyError::Missing)), rule, || {
            format!("{answer:?}")
        });
    }
}

/// A proof is bound to what it signs: the signature of one file does not carry over to another.
fn replay(cx: &mut Cx<'_>, s: &Signed) {
    let other = b"zzconf tamper: another artifact that was never signed";
    let Some((path, digest)) = cx.file(other, "replay") else {
        return;
    };
    let rule = "replay: the signature of one file on another file is an Err";
    let request = VerifyRequest::new(&path, &digest, &s.purpose)
        .with_signature(&s.sig)
        .at(NOW);
    if let Some(answer) = cx.verify(&request, rule) {
        cx.expect(answer.is_err(), rule, || format!("{answer:?}"));
    }
    let rule = "replay: the other file under the first file's hash is DigestMismatch";
    let request = VerifyRequest::new(&path, &s.digest, &s.purpose)
        .with_signature(&s.sig)
        .at(NOW);
    if let Some(answer) = cx.verify(&request, rule) {
        cx.expect(
            matches!(answer, Err(VerifyError::DigestMismatch)),
            rule,
            || format!("{answer:?}"),
        );
    }
    let rule = "replay: a proof for one file is not equal to the proof for another";
    let key = cx.fx.key();
    if let Some(second) = cx.signed(other, &key, rule) {
        let (a, b) = (cx.verify_signed(s, rule), cx.verify_signed(&second, rule));
        if let (Some(Ok(a)), Some(Ok(b))) = (a, b) {
            cx.expect(a != b && a.digest() != b.digest(), rule, || {
                "equal proofs".into()
            });
        }
    }
}

fn malformed(cx: &mut Cx<'_>, s: &Signed) {
    let junk: [(&str, Vec<u8>); 6] = [
        ("a single byte", vec![0]),
        ("a non-UTF-8 text", vec![0xFF, 0xFE, 0xFD, 0x00, 0x80]),
        ("only zero bytes", vec![0; 4096]),
        ("a very long text", vec![b'a'; 1 << 20]),
        ("new lines only", b"\n\n\n\n".to_vec()),
        ("the artifact itself", s.bytes.clone()),
    ];
    for (name, sig) in junk {
        let rule = format!("malformed: {name} as a signature is an Err, never a panic");
        let request = VerifyRequest::new(&s.path, &s.digest, &s.purpose)
            .with_signature(&sig)
            .at(NOW);
        if let Some(answer) = cx.verify(&request, &rule) {
            cx.expect(answer.is_err(), &rule, || format!("{answer:?}"));
        }
    }
    let gone = s.path.with_file_name("zzconf-not-there.bin");
    let dir = s
        .path
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_default();
    for (name, path) in [("a file that is not there", gone), ("a directory", dir)] {
        let rule = format!("malformed: {name} as the artifact is an Err, never a panic");
        let request = VerifyRequest::new(&path, &s.digest, &s.purpose)
            .with_signature(&s.sig)
            .at(NOW);
        if let Some(answer) = cx.verify(&request, &rule) {
            cx.expect(answer.is_err(), &rule, || format!("{answer:?}"));
        }
    }
    let rule = "malformed: an empty file with the hash of other bytes is DigestMismatch";
    if let Some((path, _)) = cx.file(&[], rule) {
        let wrong = Digest::of(b"x");
        let request = VerifyRequest::new(&path, &wrong, &s.purpose)
            .with_signature(&s.sig)
            .at(NOW);
        if let Some(answer) = cx.verify(&request, rule) {
            cx.expect(
                matches!(answer, Err(VerifyError::DigestMismatch)),
                rule,
                || format!("{answer:?}"),
            );
        }
    }
}
