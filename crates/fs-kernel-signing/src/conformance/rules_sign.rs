//! `Signer`: signs what it was asked to sign, with a key it has, and says a typed no otherwise.
//!
//! Pattern: Template method (the rules of one group, each one a few checks through the trait).

use super::cx::Cx;
use crate::{Digest, KeyRef, SignError, SignRequest, Signature};

const BYTES: &[u8] = b"zzconf signer: the bytes of an artifact";

pub(super) fn rules(cx: &mut Cx<'_>) {
    sign_good(cx);
    refusals(cx);
    public_keys(cx);
    unreachable(cx);
}

fn sign_good(cx: &mut Cx<'_>) {
    let key = cx.fx.key();
    let purpose = cx.purpose();
    let Some((path, digest)) = cx.file(BYTES, "sign") else {
        return;
    };
    let made = cx.fx.signer().sign(&SignRequest {
        artifact: &path,
        digest: &digest,
        key: &key,
        purpose: &purpose,
    });
    match made {
        Ok(Signature::Detached { file }) => {
            cx.expect(
                file.is_file(),
                "sign: a detached signature is a file that exists",
                || format!("{}", file.display()),
            );
            cx.expect(
                file != path,
                "sign: the signature file is not the artifact",
                || format!("{}", file.display()),
            );
            let kept = std::fs::read(&path).ok().as_deref() == Some(BYTES);
            cx.expect(
                kept,
                "sign: a detached signature leaves the artifact unchanged",
                String::new,
            );
        }
        Ok(Signature::Embedded { .. }) => {
            cx.skip("sign: embedded signature kinds are not covered by this kit");
        }
        Err(e) => cx.fail(
            "sign: a key the signer has signs a matching file",
            &format!("{e:?}"),
        ),
    }
}

fn refusals(cx: &mut Cx<'_>) {
    let Some((path, digest)) = cx.file(BYTES, "sign: refusals") else {
        return;
    };
    let purpose = cx.purpose();
    let Some(unknown) = KeyRef::new("zzconf-no-such-key") else {
        return;
    };
    let signer = cx.fx.signer();
    let answer = cx.guarded("sign: an unknown key is UnknownKey", || {
        signer.sign(&SignRequest {
            artifact: &path,
            digest: &digest,
            key: &unknown,
            purpose: &purpose,
        })
    });
    if let Some(answer) = answer {
        cx.expect(
            matches!(answer, Err(SignError::UnknownKey(_))),
            "sign: an unknown key is UnknownKey, never a signature",
            || format!("{answer:?}"),
        );
    }
    let other = Digest::of(b"zzconf signer: some other bytes");
    let key = cx.fx.key();
    let answer = signer.sign(&SignRequest {
        artifact: &path,
        digest: &other,
        key: &key,
        purpose: &purpose,
    });
    cx.expect(
        matches!(answer, Err(SignError::DigestMismatch)),
        "sign: a file that does not have the hash of the request is DigestMismatch",
        || format!("{answer:?}"),
    );
    let gone = path.with_file_name("zzconf-not-there.bin");
    let answer = signer.sign(&SignRequest {
        artifact: &gone,
        digest: &digest,
        key: &key,
        purpose: &purpose,
    });
    cx.expect(
        matches!(
            answer,
            Err(SignError::Failed(_) | SignError::DigestMismatch)
        ),
        "sign: a file that is not there is a typed error, never a signature",
        || format!("{answer:?}"),
    );
}

fn public_keys(cx: &mut Cx<'_>) {
    let signer = cx.fx.signer();
    let key = cx.fx.key();
    let first = signer.public_key(&key);
    cx.expect(
        first.as_ref().is_ok_and(|k| !k.bytes.is_empty()),
        "public_key: a known key has public bytes (and a fingerprint, by its type)",
        || format!("{first:?}"),
    );
    cx.expect(
        first == signer.public_key(&key),
        "public_key: the same key gives the same answer",
        || "two answers differ".into(),
    );
    if let Some(other) = cx.fx.other_key() {
        let fp = |k: &KeyRef| signer.public_key(k).map(|p| p.fingerprint);
        cx.expect(
            fp(&key).is_ok() && fp(&key) != fp(&other),
            "public_key: two keys have two fingerprints",
            || format!("{:?} {:?}", fp(&key), fp(&other)),
        );
    } else {
        cx.skip("public_key: the fixture has no second key");
    }
    if let Some(unknown) = KeyRef::new("zzconf-no-such-key") {
        let answer = signer.public_key(&unknown);
        cx.expect(
            matches!(answer, Err(SignError::UnknownKey(_))),
            "public_key: an unknown key is UnknownKey",
            || format!("{answer:?}"),
        );
    }
}

/// A signer that cannot reach its key store answers a typed refusal and never invents a signature.
fn unreachable(cx: &mut Cx<'_>) {
    let Some(signer) = cx.fx.unreachable_signer() else {
        cx.skip("sign: the fixture has no signer that cannot sign");
        return;
    };
    let Some((path, digest)) = cx.file(BYTES, "sign: unreachable") else {
        return;
    };
    let key = cx.fx.key();
    let purpose = cx.purpose();
    let answer = signer.sign(&SignRequest {
        artifact: &path,
        digest: &digest,
        key: &key,
        purpose: &purpose,
    });
    cx.expect(
        matches!(answer, Err(SignError::Refused(_) | SignError::Failed(_))),
        "sign: a signer that cannot sign answers Refused or Failed, never a made-up signature",
        || format!("{answer:?}"),
    );
    let mut sig = path.clone().into_os_string();
    sig.push(".sig");
    let sig = std::path::PathBuf::from(sig);
    cx.expect(
        !sig.exists(),
        "sign: a refused signing leaves no signature file behind",
        || format!("{} exists", sig.display()),
    );
}
