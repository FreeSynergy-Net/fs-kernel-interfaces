//! The conformance rules of `fs-kernel-signing` against the fake, and against fixtures that offer less.
//!
//! Pattern: none (tests). Red when the fake breaks a rule, or when the rules stop noticing.
//! The crate has no implementor other than the fake (and the `Bench` verifier of `tests/stage.rs`).

use fs_kernel_signing::conformance::{ConformanceFixture, run_conformance};
use fs_kernel_signing::fake::FakeSigning;
use fs_kernel_signing::{KeyRef, Signer, Stage, Verifier};
use std::path::PathBuf;

fn fake() -> FakeSigning {
    FakeSigning::new(env!("CARGO_TARGET_TMPDIR"))
}

#[test]
fn the_fake_passes_every_rule_except_the_named_skips() {
    let report = run_conformance(&fake());
    assert!(
        report.failures().is_empty(),
        "failed: {:#?}",
        report.failures()
    );
    assert!(
        report.checked() >= 75,
        "only {} checks ran",
        report.checked()
    );
    let skipped: Vec<_> = report.skipped().iter().map(ToString::to_string).collect();
    // The contract is silent on these (listed as questions in the report of the kit): named, never passed.
    assert_eq!(skipped.len(), 3, "skipped: {skipped:#?}");
    assert!(
        skipped
            .iter()
            .all(|s| s.contains("not part of the contract")),
        "{skipped:#?}"
    );
    assert!(!report.is_complete(), "a named skip is never complete");
}

#[test]
fn a_second_run_on_the_same_directory_passes_too() {
    let fx = fake();
    let (first, again) = (run_conformance(&fx), run_conformance(&fx));
    assert!(
        first.failures().is_empty() && again.failures().is_empty(),
        "{:#?}",
        again.failures()
    );
    assert_eq!(first.checked(), again.checked());
}

/// Offers only the three required objects: every optional hook says "cannot".
struct Bare(FakeSigning);

impl ConformanceFixture for Bare {
    fn signer(&self) -> Box<dyn Signer> {
        self.0.signer()
    }
    fn verifier(&self) -> Box<dyn Verifier> {
        self.0.verifier()
    }
    fn stage(&self) -> Box<dyn Stage> {
        self.0.stage()
    }
    fn workdir(&self) -> PathBuf {
        self.0.workdir()
    }
    fn key(&self) -> KeyRef {
        self.0.key()
    }
}

#[test]
fn a_fixture_without_the_optional_hooks_is_skipped_never_passed() {
    let report = run_conformance(&Bare(fake()));
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    for part in [
        "not trust",
        "revoked",
        "time-bound",
        "cannot sign",
        "fill a stage",
        "second key",
    ] {
        assert!(
            report.skipped().iter().any(|s| s.contains(part)),
            "no skip names {part}: {:#?}",
            report.skipped()
        );
    }
    assert!(!report.is_complete());
}

/// A workdir that cannot be written: every setup fails and says so, nothing panics, nothing passes by luck.
struct NoDisk(FakeSigning, PathBuf);

impl ConformanceFixture for NoDisk {
    fn signer(&self) -> Box<dyn Signer> {
        self.0.signer()
    }
    fn verifier(&self) -> Box<dyn Verifier> {
        self.0.verifier()
    }
    fn stage(&self) -> Box<dyn Stage> {
        self.0.stage()
    }
    fn workdir(&self) -> PathBuf {
        self.1.join("zzconf-below-a-file")
    }
    fn key(&self) -> KeyRef {
        self.0.key()
    }
}

#[test]
fn a_directory_that_cannot_be_written_is_a_failure_of_the_setup() {
    // A path below a regular file can be a directory on no system (a fixed unix path like /proc/x exists on Windows).
    let file = std::env::temp_dir().join(format!("zzconf-a-file-{}", std::process::id()));
    std::fs::write(&file, b"not a directory").expect("a temp file");
    let report = run_conformance(&NoDisk(fake(), file.clone()));
    std::fs::remove_file(&file).expect("the temp file is removed");
    assert!(
        report.failures().iter().any(|f| f.contains("setup")),
        "{:#?}",
        report.failures()
    );
    assert!(!report.is_complete());
}
