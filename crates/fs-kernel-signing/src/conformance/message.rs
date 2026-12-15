//! The conformance rules of the bytes kind: every [`MessageVerifier`] (Ed25519 and any later key type) must pass them.
//!
//! Pattern: Template method (a fixed list of rules, each one checked against the object under test). Fail closed:
//! whatever is not clearly a yes is an `Err`, and a panic of the object is a failure of the rule.

use std::panic::{AssertUnwindSafe, catch_unwind};

use fs_kernel_fixture_kit::Report;

use crate::{
    MessageKey, MessageRequest, MessageVerified, MessageVerifier, MessageVerifyError, SignatureKind,
};

/// Pattern: Adapter - What a bytes-kind implementor under test offers: its verifier, a usable key with the means to sign
/// for it (the fixture holds the private half; the kit never sees it) and, optionally, keys that must be told apart.
pub trait MessageFixture: Send + Sync {
    /// The verifier under test.
    fn verifier(&self) -> Box<dyn MessageVerifier>;

    /// A usable public key.
    fn key(&self) -> MessageKey;

    /// A signature over `message` made with the private half of `key`; `None` for a key the fixture does not hold.
    fn signature_of(&self, key: &MessageKey, message: &[u8]) -> Option<Vec<u8>>;

    /// A second usable key, different from [`Self::key`]. `None`: the rules of another key are skipped.
    fn other_key(&self) -> Option<MessageKey> {
        None
    }

    /// Bytes the kind must refuse as a key (malformed, wrong length, a weak key). `None`: the rules of bad keys are skipped.
    fn unusable_key(&self) -> Option<MessageKey> {
        None
    }
}

type Answer = Result<MessageVerified, MessageVerifyError>;

fn ask(
    report: &mut Report,
    rule: &str,
    verifier: &dyn MessageVerifier,
    request: &MessageRequest<'_>,
) -> Option<Answer> {
    let answer = catch_unwind(AssertUnwindSafe(|| verifier.verify(request)));
    if answer.is_err() {
        report.fail(rule, Some("the object under test panicked"));
    }
    answer.ok()
}

fn expect_err(report: &mut Report, rule: &str, answer: Option<Answer>) {
    if let Some(answer) = answer {
        match answer {
            Err(_) => report.ensure(true, rule),
            Ok(_) => report.fail(rule, Some("accepted what must be refused")),
        }
    }
}

/// Run ALL rules against the verifier of `fixture`.
pub fn run_message_conformance(fixture: &dyn MessageFixture) -> Report {
    let mut report = Report::default();
    let verifier = fixture.verifier();
    let key = fixture.key();
    let message: &[u8] = b"the bytes a device signed";
    let Some(signature) = fixture.signature_of(&key, message) else {
        report.fail("message: setup, sign with the usable key", None);
        return report;
    };
    good(&mut report, fixture, &*verifier, &key, message, &signature);
    tampered(&mut report, &*verifier, &key, message, &signature);
    keys(&mut report, fixture, &*verifier, message, &signature);
    report
}

fn good(
    report: &mut Report,
    fixture: &dyn MessageFixture,
    v: &dyn MessageVerifier,
    key: &MessageKey,
    msg: &[u8],
    sig: &[u8],
) {
    let rule = "message: the good path";
    report.ensure(
        catch_unwind(AssertUnwindSafe(|| v.accepts_key(key))).unwrap_or(false),
        "message: the usable key is accepted",
    );
    if let Some(answer) = ask(report, rule, v, &MessageRequest::new(msg, sig, key)) {
        match answer {
            Ok(proof) => {
                report.ensure(proof.key() == key, "message: the proof names the key");
                report.ensure(
                    proof.kind() == v.key() && proof.kind() != SignatureKind::NONE,
                    "message: the proof names the kind of the verifier, never none",
                );
            }
            Err(e) => report.fail(rule, Some(&format!("refused a good signature: {e:?}"))),
        }
    }
    // The empty message is a message like any other.
    let rule = "message: the empty message signs and verifies";
    match fixture.signature_of(key, &[]) {
        Some(own) => match ask(report, rule, v, &MessageRequest::new(&[], &own, key)) {
            Some(Ok(_)) => report.ensure(true, rule),
            Some(Err(e)) => report.fail(rule, Some(&format!("{e:?}"))),
            None => {}
        },
        None => report.skip("message: the empty message signs and verifies (fixture cannot sign)"),
    }
}

fn tampered(
    report: &mut Report,
    v: &dyn MessageVerifier,
    key: &MessageKey,
    msg: &[u8],
    sig: &[u8],
) {
    let mut changed = msg.to_vec();
    changed[0] ^= 1;
    let answer = ask(
        report,
        "message: tamper, the first byte of the message changed",
        v,
        &MessageRequest::new(&changed, sig, key),
    );
    expect_err(
        report,
        "message: tamper, the first byte of the message changed",
        answer,
    );
    let answer = ask(
        report,
        "message: tamper, the message cut by a byte",
        v,
        &MessageRequest::new(&msg[..msg.len() - 1], sig, key),
    );
    expect_err(report, "message: tamper, the message cut by a byte", answer);
    let mut extended = msg.to_vec();
    extended.push(0);
    let answer = ask(
        report,
        "message: tamper, the message extended by a byte",
        v,
        &MessageRequest::new(&extended, sig, key),
    );
    expect_err(
        report,
        "message: tamper, the message extended by a byte",
        answer,
    );
    let mut bad = sig.to_vec();
    bad[0] ^= 1;
    let answer = ask(
        report,
        "message: tamper, a changed byte of the signature",
        v,
        &MessageRequest::new(msg, &bad, key),
    );
    expect_err(
        report,
        "message: tamper, a changed byte of the signature",
        answer,
    );
    for (what, odd) in [
        ("cut", sig[..sig.len() - 1].to_vec()),
        ("extended", [sig, &[0]].concat()),
        ("empty", Vec::new()),
    ] {
        let rule = format!("message: tamper, a {what} signature is refused and never panics");
        let answer = ask(report, &rule, v, &MessageRequest::new(msg, &odd, key));
        expect_err(report, &rule, answer);
    }
}

fn keys(
    report: &mut Report,
    fixture: &dyn MessageFixture,
    v: &dyn MessageVerifier,
    msg: &[u8],
    sig: &[u8],
) {
    if let Some(other) = fixture.other_key() {
        let rule = "message: the signature of one key does not fit another key";
        let answer = ask(report, rule, v, &MessageRequest::new(msg, sig, &other));
        expect_err(report, rule, answer);
        let rule = "message: a second usable key signs for itself";
        match fixture.signature_of(&other, msg) {
            Some(own) => match ask(report, rule, v, &MessageRequest::new(msg, &own, &other)) {
                Some(Ok(_)) => report.ensure(true, rule),
                Some(Err(e)) => report.fail(rule, Some(&format!("{e:?}"))),
                None => {}
            },
            None => {
                report.skip("message: a second usable key signs for itself (fixture cannot sign)");
            }
        }
    } else {
        report.skip("message: the signature of one key does not fit another key (no second key)");
    }
    if let Some(bad) = fixture.unusable_key() {
        let rule = "message: an unusable key is not accepted";
        report.ensure(!v.accepts_key(&bad), rule);
        let rule = "message: an unusable key is BadKey, never a proof";
        let answer = ask(report, rule, v, &MessageRequest::new(msg, sig, &bad));
        match answer {
            Some(Err(MessageVerifyError::BadKey)) => report.ensure(true, rule),
            Some(other) => report.fail(rule, Some(&format!("answered {other:?}"))),
            None => {}
        }
    } else {
        report.skip("message: an unusable key is not accepted (no unusable key offered)");
    }
}
