//! The context of a conformance run: the fixture, the report and the small helpers the rules share.
//!
//! Pattern: Test helper (a setup that fails is a failure of the rule, never a panic; a panic of the object under
//! test is a failure of the rule too). The `Cx` holds the only `&mut Report`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use super::fixture::ConformanceFixture;
use crate::{
    CheckedName, Digest, KeyRef, Purpose, SignRequest, Signature, Verified, VerifyError,
    VerifyRequest,
};
use fs_kernel_fixture_kit::Report;

/// The two standard purposes the rules sign for (the first two of the data of the crate).
fn two_purposes() -> [Purpose; 2] {
    let mut standard = Purpose::standard().into_iter();
    let mut take = |fallback: &str| {
        standard
            .next()
            .unwrap_or_else(|| Purpose::parse(fallback).expect("a purpose"))
    };
    [take("package"), take("catalog")]
}

static RUNS: AtomicU64 = AtomicU64::new(0);

/// The time the rules judge at (Unix seconds); the verifier must use it, not its own clock.
pub(crate) const NOW: u64 = 1_800_000_000;

/// A signed artifact on disk.
pub(crate) struct Signed {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
    pub digest: Digest,
    pub sig: Vec<u8>,
    pub purpose: Purpose,
}

/// Fixture, report and a counter for the files of one run.
pub(crate) struct Cx<'a> {
    pub fx: &'a dyn ConformanceFixture,
    report: Report,
    n: u32,
    run: u64,
    purposes: [Purpose; 2],
}

impl<'a> Cx<'a> {
    pub(crate) fn new(fx: &'a dyn ConformanceFixture) -> Self {
        Self {
            fx,
            report: Report::default(),
            n: 0,
            run: RUNS.fetch_add(1, Ordering::Relaxed),
            purposes: two_purposes(),
        }
    }

    /// The purpose the rules sign for and expect, unless a rule says otherwise.
    pub(crate) fn purpose(&self) -> Purpose {
        self.purposes[0].clone()
    }

    /// Another purpose than [`Self::purpose`].
    pub(crate) fn other_purpose(&self) -> Purpose {
        self.purposes[1].clone()
    }

    pub(crate) fn into_report(self) -> Report {
        self.report
    }

    /// One check: it held, or it failed and `why` (made only then) says what was seen instead.
    pub(crate) fn expect(&mut self, ok: bool, rule: &str, why: impl FnOnce() -> String) {
        if ok {
            self.report.ensure(true, rule);
        } else {
            self.report.fail(rule, Some(&why()));
        }
    }

    pub(crate) fn fail(&mut self, rule: &str, why: &str) {
        self.report.fail(rule, Some(why));
    }

    pub(crate) fn skip(&mut self, rule: &str) {
        self.report.skip(rule);
    }

    /// Runs `ask`; a panic is a failure of the rule and the answer is lost.
    pub(crate) fn guarded<T>(&mut self, rule: &str, ask: impl FnOnce() -> T) -> Option<T> {
        let answer = catch_unwind(AssertUnwindSafe(ask));
        if answer.is_err() {
            self.fail(rule, "the object under test panicked");
        }
        answer.ok()
    }

    /// A file with `bytes` in a fresh directory below the workdir.
    pub(crate) fn file(&mut self, bytes: &[u8], rule: &str) -> Option<(PathBuf, Digest)> {
        self.n += 1;
        let dir = self.fx.workdir().join(format!(
            "zzconf-{}-{}-{}",
            std::process::id(),
            self.run,
            self.n
        ));
        let path = dir.join("artifact.bin");
        let made = std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, bytes));
        if let Err(e) = made {
            self.fail(&format!("{rule}: setup, write a file"), &e.to_string());
            return None;
        }
        Some((path, Digest::of(bytes)))
    }

    /// `bytes` written to disk and signed with `key`; the detached signature read back.
    pub(crate) fn signed(&mut self, bytes: &[u8], key: &KeyRef, rule: &str) -> Option<Signed> {
        let purpose = self.purpose();
        self.signed_for(bytes, key, &purpose, rule)
    }

    /// Like [`Self::signed`], for `purpose`.
    pub(crate) fn signed_for(
        &mut self,
        bytes: &[u8],
        key: &KeyRef,
        purpose: &Purpose,
        rule: &str,
    ) -> Option<Signed> {
        let (path, digest) = self.file(bytes, rule)?;
        let made = self.fx.signer().sign(&SignRequest {
            artifact: &path,
            digest: &digest,
            key,
            purpose,
        });
        match made {
            Ok(Signature::Detached { file }) => {
                self.read_signature(path, bytes, digest, &file, purpose, rule)
            }
            Ok(Signature::Embedded { .. }) => {
                self.skip(&format!(
                    "{rule}: embedded signature kinds are not covered by this kit"
                ));
                None
            }
            Err(e) => {
                self.fail(&format!("{rule}: setup, sign"), &format!("{e:?}"));
                None
            }
        }
    }

    fn read_signature(
        &mut self,
        path: PathBuf,
        bytes: &[u8],
        digest: Digest,
        file: &std::path::Path,
        purpose: &Purpose,
        rule: &str,
    ) -> Option<Signed> {
        match std::fs::read(file) {
            Ok(sig) => Some(Signed {
                path,
                bytes: bytes.to_vec(),
                digest,
                sig,
                purpose: purpose.clone(),
            }),
            Err(e) => {
                self.fail(
                    &format!("{rule}: setup, read the signature file"),
                    &e.to_string(),
                );
                None
            }
        }
    }

    /// The verifier's answer for `request`, a panic counted as a failure of `rule`.
    pub(crate) fn verify(
        &mut self,
        request: &VerifyRequest<'_>,
        rule: &str,
    ) -> Option<Result<Verified, VerifyError>> {
        let verifier = self.fx.verifier();
        self.guarded(rule, || verifier.verify(request))
    }

    /// The answer for the signed artifact as it is, judged at [`NOW`].
    pub(crate) fn verify_signed(
        &mut self,
        s: &Signed,
        rule: &str,
    ) -> Option<Result<Verified, VerifyError>> {
        self.verify(
            &VerifyRequest::new(&s.path, &s.digest, &s.purpose)
                .with_signature(&s.sig)
                .at(NOW),
            rule,
        )
    }
}
