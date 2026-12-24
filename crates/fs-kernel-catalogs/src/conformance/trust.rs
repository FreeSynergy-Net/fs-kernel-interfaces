//! Pattern: Template method (a fixed list of rules) – the rules for a trust object ([`SourceTrust`]), run by every
//! implementor.

use fs_kernel_fixture_kit::Report;

use crate::{Claims, Fetched, FileName, Memory, Proofs, Source, SourceTrust, TrustRefusal};

/// A catalog file the object under test vouches for at first contact, with what it needs for that.
#[derive(Debug, Clone, Copy)]
pub struct TrustFixture<'a> {
    /// The source the file comes from.
    pub source: &'a Source,
    /// The name of the file in its source.
    pub name: &'a FileName,
    /// The bytes of the file.
    pub file: &'a [u8],
    /// Its claims; the expiry must be after [`TrustFixture::now`].
    pub claims: Claims,
    /// Now, in seconds since the Unix epoch.
    pub now: u64,
    /// The proofs the source delivers beside the file; with these the object vouches at first contact.
    pub proofs: &'a dyn Proofs,
}

/// The rules for one trust object: it vouches for the good file at first contact (so an object that refuses
/// everything does not pass), and a memory that cannot be read ([`Memory::Unreadable`]) is [`TrustRefusal::Failed`]:
/// never first contact, never another refusal word.
#[must_use]
pub fn run_trust(trust: &dyn SourceTrust, fixture: &TrustFixture<'_>) -> Report {
    let mut report = Report::default();
    let fetched = |memory| {
        Fetched::new(
            fixture.source,
            fixture.name,
            fixture.file,
            fixture.claims,
            fixture.now,
            memory,
        )
        .with_proofs(fixture.proofs)
    };
    report.ensure(
        trust.check(&fetched(Memory::FirstContact)).is_ok(),
        "check: the good file is vouched for at first contact",
    );
    report.ensure(
        matches!(
            trust.check(&fetched(Memory::Unreadable)),
            Err(TrustRefusal::Failed(_))
        ),
        "check: a memory that cannot be read (Memory::Unreadable) is refused with Failed",
    );
    report
}
