//! `Verifier`: the good path, other keys, revoked keys, expiry.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::{Cx, NOW, Signed};
use crate::{Fingerprint, SignatureKind, VerifyError, VerifyRequest};

const BYTES: &[u8] = b"zzconf verifier: the bytes of an artifact";

pub(super) fn rules(cx: &mut Cx<'_>) {
    good(cx);
    other_keys(cx);
    expiry(cx);
}

fn good(cx: &mut Cx<'_>) {
    let key = cx.fx.key();
    let Some(s) = cx.signed(BYTES, &key, "verify") else {
        return;
    };
    let Some(answer) = cx.verify_signed(&s, "verify: a good signature") else {
        return;
    };
    let verifier = cx.fx.verifier();
    match &answer {
        Ok(proof) => {
            cx.expect(
                proof.digest() == &s.digest,
                "verify: the proof carries the hash that was checked",
                || format!("{}", proof.digest()),
            );
            cx.expect(
                proof.purpose() == &s.purpose,
                "verify: the proof carries the purpose of the request",
                || proof.purpose().to_string(),
            );
            cx.expect(
                proof.kind() == verifier.key(),
                "verify: the proof names the kind of its verifier",
                || proof.kind().to_owned(),
            );
            cx.expect(
                Fingerprint::parse(proof.fingerprint().as_str()).as_ref()
                    == Ok(proof.fingerprint()),
                "verify: the proof names the key that signed, in the canonical form",
                || proof.fingerprint().to_string(),
            );
            let public = cx.fx.signer().public_key(&key).map(|p| p.fingerprint);
            cx.expect(
                public.as_ref() == Ok(proof.fingerprint()),
                "verify: the proof's fingerprint is the PRIMARY key's, the signer's fingerprint of that key",
                || format!("{public:?} / {}", proof.fingerprint()),
            );
        }
        Err(e) => cx.fail(
            "verify: a signature over the bytes verifies",
            &format!("{e:?}"),
        ),
    }
    let again = cx.verify_signed(&s, "verify: twice");
    cx.expect(
        again.as_ref() == Some(&answer),
        "verify: the same request gives the same answer",
        String::new,
    );
    cx.expect(
        verifier.key() != SignatureKind::NONE,
        "verify: no verifier is registered under the kind none",
        || verifier.key().to_owned(),
    );
}

/// Never `Ok`, never a panic: the answer is exactly this kind of refusal.
fn refused(cx: &mut Cx<'_>, s: &Signed, rule: &str, is: impl Fn(&VerifyError) -> bool) {
    if let Some(answer) = cx.verify_signed(s, rule) {
        cx.expect(answer.as_ref().is_err_and(is), rule, || {
            format!("{answer:?}")
        });
    }
}

fn other_keys(cx: &mut Cx<'_>) {
    let unknown = |e: &VerifyError| matches!(e, VerifyError::UnknownKey(_));
    match cx.fx.other_key() {
        Some(key) => {
            if let Some(s) = cx.signed(BYTES, &key, "verify: other key") {
                refused(
                    cx,
                    &s,
                    "verify: a key the verifier does not trust is UnknownKey",
                    unknown,
                );
            }
        }
        None => cx.skip("verify: the fixture has no key the verifier does not trust"),
    }
    match cx.fx.revoked_key() {
        Some(key) => {
            if let Some(s) = cx.signed(BYTES, &key, "verify: revoked key") {
                refused(
                    cx,
                    &s,
                    "verify: a revoked key is UnknownKey, never a yes",
                    unknown,
                );
            }
        }
        None => cx.skip("verify: the fixture has no revoked key"),
    }
}

/// A proof that stops counting: a yes before its end, an `Err` after it, whatever the system clock says.
fn expiry(cx: &mut Cx<'_>) {
    let key = cx.fx.key();
    let purpose = cx.purpose();
    let Some((path, digest)) = cx.file(BYTES, "time") else {
        return;
    };
    let until = NOW + 1_000;
    let Some(made) = cx.fx.sign_until(
        &crate::SignRequest {
            artifact: &path,
            digest: &digest,
            key: &key,
            purpose: &purpose,
        },
        until,
    ) else {
        cx.skip("time: the fixture cannot make a time-bound signature");
        return;
    };
    let sig = match made {
        Ok(crate::Signature::Detached { file }) => std::fs::read(&file).ok(),
        _ => None,
    };
    let Some(sig) = sig else {
        cx.fail(
            "time: setup, a time-bound signature",
            "no detached signature was made",
        );
        return;
    };
    let at = |cx: &mut Cx<'_>, rule: &str, now: Option<u64>| {
        let mut request = VerifyRequest::new(&path, &digest, &purpose).with_signature(&sig);
        request.now = now;
        cx.verify(&request, rule)
    };
    if let Some(answer) = at(cx, "time: before the end", Some(NOW)) {
        cx.expect(
            answer.is_ok(),
            "time: a proof before its end verifies",
            || format!("{answer:?}"),
        );
    }
    for (rule, now) in [
        (
            "time: a proof after its end is Expired, judged at the caller's time",
            Some(until + 1),
        ),
        ("time: a proof far after its end is Expired", Some(u64::MAX)),
    ] {
        if let Some(answer) = at(cx, rule, now) {
            cx.expect(matches!(answer, Err(VerifyError::Expired)), rule, || {
                format!("{answer:?}")
            });
        }
    }
    // Ended in 1970: with no time in the request the verifier uses its own clock and must refuse.
    let old = cx.fx.sign_until(
        &crate::SignRequest {
            artifact: &path,
            digest: &digest,
            key: &key,
            purpose: &purpose,
        },
        1,
    );
    let old = match old {
        Some(Ok(crate::Signature::Detached { file })) => std::fs::read(&file).ok(),
        _ => None,
    };
    if let Some(old) = old {
        let rule = "time: with no time in the request an old proof is Expired at the system clock";
        let request = VerifyRequest::new(&path, &digest, &purpose).with_signature(&old);
        if let Some(answer) = cx.verify(&request, rule) {
            cx.expect(matches!(answer, Err(VerifyError::Expired)), rule, || {
                format!("{answer:?}")
            });
        }
    }
}
