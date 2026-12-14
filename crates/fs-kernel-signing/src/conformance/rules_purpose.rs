//! What a signature is FOR: made for one purpose, it never verifies for another, for none, or for two.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait). Domain separation: the
//! purpose is part of what the signature covers, the verifier checks it last (after hash and signature), exactly ONE
//! purpose counts, and a purpose outside the covered part is ignored.

use super::cx::{Cx, NOW, Signed};
use crate::{Purpose, SignRequest, Signature, VerifyError, VerifyRequest};

const BYTES: &[u8] = b"zzconf purpose: the bytes of an artifact";

type Answer = Option<Result<crate::Verified, VerifyError>>;

pub(super) fn rules(cx: &mut Cx<'_>) {
    made_for(cx);
    other_purposes(cx);
    missing(cx);
    inside_the_signed_part(cx);
    exactly_one(cx);
    outside_the_signed_part(cx);
    single_purpose(cx);
}

/// The answer for the signature `sig` of `s`, when the caller expects `expected`.
fn verify_as(cx: &mut Cx<'_>, s: &Signed, sig: &[u8], expected: &Purpose, rule: &str) -> Answer {
    let request = VerifyRequest::new(&s.path, &s.digest, expected)
        .with_signature(sig)
        .at(NOW);
    cx.verify(&request, rule)
}

/// A signature whose signed part names exactly `purposes` (the hook of the fixture), as `Signed` for `expected`.
fn naming(cx: &mut Cx<'_>, purposes: &[Purpose], expected: &Purpose, rule: &str) -> Option<Signed> {
    let key = cx.fx.key();
    let (path, digest) = cx.file(BYTES, rule)?;
    let request = SignRequest {
        artifact: &path,
        digest: &digest,
        key: &key,
        purpose: expected,
    };
    let made = cx.fx.sign_naming(&request, purposes)?;
    let sig = match &made {
        Ok(Signature::Detached { file }) => std::fs::read(file).ok(),
        _ => None,
    };
    let Some(sig) = sig else {
        cx.fail(&format!("{rule}: setup, sign"), &format!("{made:?}"));
        return None;
    };
    Some(Signed {
        path,
        bytes: BYTES.to_vec(),
        digest,
        sig,
        purpose: expected.clone(),
    })
}

fn made_for(cx: &mut Cx<'_>) {
    let key = cx.fx.key();
    for purpose in [cx.purpose(), cx.other_purpose()] {
        let rule = "purpose: a signature verifies for the purpose it was made for";
        let Some(s) = cx.signed_for(BYTES, &key, &purpose, rule) else {
            continue;
        };
        if let Some(answer) = verify_as(cx, &s, &s.sig, &purpose, rule) {
            cx.expect(answer.is_ok(), rule, || format!("{purpose}: {answer:?}"));
        }
    }
}

fn other_purposes(cx: &mut Cx<'_>) {
    let key = cx.fx.key();
    let rule = "purpose: a signature made for one purpose is WrongPurpose for every other";
    let both = [cx.purpose(), cx.other_purpose()];
    for (made, wanted) in [(&both[0], &both[1]), (&both[1], &both[0])] {
        let Some(s) = cx.signed_for(BYTES, &key, made, rule) else {
            continue;
        };
        if let Some(answer) = verify_as(cx, &s, &s.sig, wanted, rule) {
            let held = matches!(
                &answer,
                Err(VerifyError::WrongPurpose { expected, found })
                    if expected == wanted && found.as_ref() == Some(made)
            );
            cx.expect(held, rule, || {
                format!("made for {made}, expected {wanted}: {answer:?}")
            });
        }
    }
}

fn missing(cx: &mut Cx<'_>) {
    let purpose = cx.purpose();
    let rule = "purpose: a signature without a purpose is WrongPurpose, never a yes";
    let Some(s) = naming(cx, &[], &purpose, rule) else {
        cx.skip("purpose: the fixture cannot make a signature without a purpose");
        return;
    };
    if let Some(answer) = verify_as(cx, &s, &s.sig, &purpose, rule) {
        let held = matches!(&answer, Err(VerifyError::WrongPurpose { found: None, .. }));
        cx.expect(held, rule, || format!("{answer:?}"));
    }
}

fn inside_the_signed_part(cx: &mut Cx<'_>) {
    let (key, made, other) = (cx.fx.key(), cx.purpose(), cx.other_purpose());
    let rule = "purpose: the purpose is inside the signed part (a changed purpose is never a yes)";
    let Some(s) = cx.signed_for(BYTES, &key, &made, rule) else {
        return;
    };
    let Some(changed) = cx.fx.with_purpose_changed(&s.sig, &other) else {
        cx.skip("purpose: the fixture cannot change the purpose of a signature");
        return;
    };
    if let Some(answer) = verify_as(cx, &s, &changed, &other, rule) {
        cx.expect(answer.is_err(), rule, || format!("{answer:?}"));
    }
}

fn exactly_one(cx: &mut Cx<'_>) {
    let (a, b) = (cx.purpose(), cx.other_purpose());
    let rule = "purpose: exactly one purpose is signed: several are WrongPurpose, never a yes";
    for names in [vec![a.clone(), b.clone()], vec![a.clone(), a.clone()]] {
        let Some(s) = naming(cx, &names, &a, rule) else {
            cx.skip("purpose: the fixture cannot make a signature with several purposes");
            return;
        };
        for expected in [&a, &b] {
            if let Some(answer) = verify_as(cx, &s, &s.sig, expected, rule) {
                let held = matches!(
                    answer,
                    Err(VerifyError::WrongPurpose { .. } | VerifyError::SeveralPurposes { .. })
                );
                cx.expect(held, rule, || {
                    format!("signed {names:?}, expected {expected}: {answer:?}")
                });
            }
        }
    }
}

/// Anyone can change the unsigned area of a signature; a purpose put there decides nothing.
fn outside_the_signed_part(cx: &mut Cx<'_>) {
    let (key, a, b) = (cx.fx.key(), cx.purpose(), cx.other_purpose());
    let rule = "purpose: a purpose outside the signed part is ignored: with none inside it is WrongPurpose";
    if let Some(s) = naming(cx, &[], &a, rule) {
        let Some(sig) = cx.fx.with_unhashed_purpose(&s.sig, &a) else {
            cx.skip("purpose: the fixture has no area of a signature outside the signed part");
            return;
        };
        if let Some(answer) = verify_as(cx, &s, &sig, &a, rule) {
            let held = matches!(&answer, Err(VerifyError::WrongPurpose { found: None, .. }));
            cx.expect(held, rule, || format!("{answer:?}"));
        }
    }
    let rule = "purpose: a purpose outside the signed part never replaces the signed one";
    let Some(s) = cx.signed_for(BYTES, &key, &a, rule) else {
        return;
    };
    let Some(sig) = cx.fx.with_unhashed_purpose(&s.sig, &b) else {
        cx.skip(
            "purpose: the fixture has no area of a signature outside the signed part (second rule)",
        );
        return;
    };
    if let Some(answer) = verify_as(cx, &s, &sig, &b, rule) {
        let held = matches!(
            &answer,
            Err(VerifyError::WrongPurpose { found, .. }) if found.as_ref() == Some(&a)
        );
        cx.expect(held, rule, || format!("{answer:?}"));
    }
}

/// A kind that carries one purpose only (embedded kinds): its signer refuses the others, its verifier too.
fn single_purpose(cx: &mut Cx<'_>) {
    let Some(one) = cx.fx.single_purpose() else {
        cx.skip("purpose: a signer refuses a purpose its kind cannot carry (the fixture is a detached kind)");
        return;
    };
    let rule = "purpose: a signer refuses a purpose its kind cannot carry";
    let other = [cx.purpose(), cx.other_purpose()]
        .into_iter()
        .find(|p| *p != one.purpose);
    let (key, Some(other)) = (cx.fx.key(), other) else {
        return;
    };
    let Some((path, digest)) = cx.file(BYTES, rule) else {
        return;
    };
    let ask = |purpose| SignRequest {
        artifact: &path,
        digest: &digest,
        key: &key,
        purpose,
    };
    let answer = one.signer.sign(&ask(&other));
    cx.expect(
        matches!(answer, Err(crate::SignError::Refused(_))),
        rule,
        || format!("{answer:?}"),
    );
    let made = one.signer.sign(&ask(&one.purpose));
    let Ok(Signature::Detached { file }) = made else {
        cx.skip(
            "purpose: the verifier of a single-purpose kind is checked on detached signatures only",
        );
        return;
    };
    let Ok(sig) = std::fs::read(file) else {
        return;
    };
    let s = Signed {
        path: path.clone(),
        bytes: BYTES.to_vec(),
        digest: digest.clone(),
        sig: sig.clone(),
        purpose: one.purpose.clone(),
    };
    let rule =
        "purpose: a verifier of a single-purpose kind refuses a request that expects another";
    let request = |expected| {
        VerifyRequest::new(&s.path, &s.digest, expected)
            .with_signature(&sig)
            .at(NOW)
    };
    let (own, foreign) = (
        one.verifier.verify(&request(&one.purpose)),
        one.verifier.verify(&request(&other)),
    );
    cx.expect(own.is_ok(), rule, || format!("its own purpose: {own:?}"));
    cx.expect(
        matches!(foreign, Err(VerifyError::WrongPurpose { .. })),
        rule,
        || format!("{foreign:?}"),
    );
}
