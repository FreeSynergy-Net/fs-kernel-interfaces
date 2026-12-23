//! The proofs and the values: what only a verifier can make, and what the door of each value refuses.
//!
//! Pattern: Template method (the rules of one group, each one a few checks). These rules hold for the crate whatever
//! the implementor; they run in every kit so a changed crate is seen by every implementor's test.

use super::cx::Cx;
use crate::{
    CheckedName, Digest, Fingerprint, KeyRef, Purpose, SignatureKind, Staged, Verified, Verifier,
    VerifyError, VerifyRequest,
};
use fs_kernel_registry::Keyed;

/// A verifier that claims the kind `none`.
struct Nobody;

impl Keyed for Nobody {
    fn key(&self) -> &str {
        SignatureKind::NONE
    }
}

impl Verifier for Nobody {
    fn verify(&self, _: &VerifyRequest<'_>) -> Result<Verified, VerifyError> {
        Err(VerifyError::Missing)
    }
}

fn fingerprint() -> Fingerprint {
    Fingerprint::parse(&"ab".repeat(20)).expect("40 hex digits")
}

pub(super) fn rules(cx: &mut Cx<'_>) {
    let digest = Digest::of(b"zzconf proof: the proved bytes");
    cx.expect(
        Verified::by(&Nobody, &Purpose::embedded(), digest.clone(), fingerprint()).is_none(),
        "proof: nothing is vouched for under the kind none",
        String::new,
    );
    staging(cx, &digest);
    values(cx);
}

fn staging(cx: &mut Cx<'_>, digest: &Digest) {
    let key = cx.fx.key();
    let rule = "proof: a stage is built only from the proved bytes";
    let Some(signed) = cx.signed(b"zzconf proof: the proved bytes", &key, rule) else {
        return;
    };
    let Some(Ok(proof)) = cx.verify_signed(&signed, rule) else {
        cx.fail(rule, "setup: the good signature did not verify");
        return;
    };
    let same = Staged::new(proof.clone(), signed.bytes.clone());
    cx.expect(
        same.is_ok(),
        "proof: the proved bytes can be staged",
        || format!("{same:?}"),
    );
    let swapped = Staged::new(proof.clone(), b"zzconf proof: a swapped package".to_vec());
    let offered = Digest::of(b"zzconf proof: a swapped package");
    cx.expect(
        swapped
            .as_ref()
            .err()
            .is_some_and(|u| u.proved == *digest && u.offered == offered),
        "proof: other bytes under the proof are Unmatched, naming both hashes",
        || format!("{swapped:?}"),
    );
    cx.expect(
        Staged::new(proof, Vec::new()).is_err(),
        "proof: empty bytes under the proof of other bytes are Unmatched",
        String::new,
    );
    let secret = b"SECRET-PACKAGE-BYTES".to_vec();
    let rule = "proof: Debug of a stage never shows the bytes";
    let Some(own) = cx.signed(&secret, &key, rule) else {
        return;
    };
    if let Some(Ok(proof)) = cx.verify_signed(&own, rule) {
        let shown = Staged::new(proof, secret).map(|s| format!("{s:?}"));
        cx.expect(
            shown.is_ok_and(|t| !t.contains("SECRET")),
            rule,
            String::new,
        );
    }
}

fn values(cx: &mut Cx<'_>) {
    let hex = "ab".repeat(32);
    cx.expect(
        Digest::parse(&hex.to_uppercase()).is_ok_and(|d| d.as_str() == hex),
        "values: a digest in upper case is folded to lower case",
        String::new,
    );
    for bad in [
        "",
        "abc",
        &"g".repeat(64),
        &"a".repeat(63),
        &"a".repeat(65),
        "../etc/passwd",
    ] {
        cx.expect(
            Digest::parse(bad).is_err(),
            "values: a text that is no SHA-256 is no digest",
            || bad.to_owned(),
        );
    }
    let fp = "ab".repeat(20);
    let spelled = format!("0x{}", fp.to_uppercase());
    let grouped: Vec<String> = fp
        .as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).to_uppercase())
        .collect();
    cx.expect(
        [spelled.as_str(), grouped.join(" ").as_str(), fp.as_str()]
            .iter()
            .all(|t| Fingerprint::parse(t).is_ok_and(|f| f.as_str() == fp)),
        "values: every spelling of a fingerprint folds into ONE canonical form",
        String::new,
    );
    for bad in [
        "",
        "abc",
        &"ab".repeat(8),
        &"g".repeat(40),
        &"a".repeat(41),
        "../x",
    ] {
        cx.expect(
            Fingerprint::parse(bad).is_err(),
            "values: a text that is no fingerprint (a key id, a path) is refused",
            || bad.to_owned(),
        );
    }
    for bad in [
        "",
        "Package",
        "-a",
        "a-",
        "a--b",
        "a/b",
        "a b",
        "a\n",
        &"a".repeat(65),
    ] {
        cx.expect(
            Purpose::parse(bad).is_err(),
            "values: a purpose is lower-case words joined by a dash",
            || format!("{bad:?}"),
        );
    }
    cx.expect(
        Purpose::standard().contains(&Purpose::embedded()) && Purpose::embedded().fits_embedded(),
        "values: the standard purposes are data and the embedded one is among them",
        String::new,
    );
    for bad in [
        "",
        "Release",
        "-key",
        "a/b",
        "..",
        "a b",
        "key\n",
        &"a".repeat(65),
    ] {
        cx.expect(
            KeyRef::new(bad).is_none() && SignatureKind::new(bad).is_none(),
            "values: a key or kind name is plain (no path, no space, no upper case, at most 64)",
            || format!("{bad:?}"),
        );
    }
    cx.expect(
        KeyRef::new("release").is_some()
            && SignatureKind::new("openpgp-detached").is_some_and(|k| !k.is_none()),
        "values: a plain name is taken",
        String::new,
    );
}
