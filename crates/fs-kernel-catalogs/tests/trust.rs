//! The rules of a trust object: an object that follows the contract passes, an object that reads a lost memory as first
//! contact (or refuses everything) is named.

use fs_kernel_catalogs::conformance::{TrustFixture, run_trust};
use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::{
    Claims, Fetched, FileName, Memory, NoProofs, Source, SourceId, SourceTrust, TrustRefusal,
    Vouched, freshness,
};
use fs_kernel_signing::Digest;

const UNREADABLE: &str =
    "check: a memory that cannot be read (Memory::Unreadable) is refused with Failed";
const FIRST_CONTACT: &str = "check: the good file is vouched for at first contact";

fn digest() -> Digest {
    Digest::parse(&"a".repeat(64)).expect("hex")
}

/// Vouches through the one claims check, as the contract says.
struct Honest;
impl Keyed for Honest {
    fn key(&self) -> &'static str {
        "honest"
    }
}
impl SourceTrust for Honest {
    fn check(&self, fetched: &Fetched<'_>) -> Result<Vouched, TrustRefusal> {
        freshness(fetched.claims, &digest(), fetched.memory, fetched.now)?;
        Ok(Vouched::by(self, fetched.claims.serial, digest()))
    }
}

/// Reads a store it cannot read as first contact.
struct Forgetful;
impl Keyed for Forgetful {
    fn key(&self) -> &'static str {
        "forgetful"
    }
}
impl SourceTrust for Forgetful {
    fn check(&self, fetched: &Fetched<'_>) -> Result<Vouched, TrustRefusal> {
        let memory = match fetched.memory {
            Memory::Unreadable => Memory::FirstContact,
            other => other,
        };
        freshness(fetched.claims, &digest(), memory, fetched.now)?;
        Ok(Vouched::by(self, fetched.claims.serial, digest()))
    }
}

/// Refuses with another word than `Failed`.
struct Muddled;
impl Keyed for Muddled {
    fn key(&self) -> &'static str {
        "muddled"
    }
}
impl SourceTrust for Muddled {
    fn check(&self, fetched: &Fetched<'_>) -> Result<Vouched, TrustRefusal> {
        match fetched.memory {
            Memory::Unreadable => Err(TrustRefusal::NoRoot),
            _ => Honest.check(fetched),
        }
    }
}

struct Refuses;
impl Keyed for Refuses {
    fn key(&self) -> &'static str {
        "refuses"
    }
}
impl SourceTrust for Refuses {
    fn check(&self, _: &Fetched<'_>) -> Result<Vouched, TrustRefusal> {
        Err(TrustRefusal::Failed("always".to_owned()))
    }
}

fn failures(trust: &dyn SourceTrust) -> Vec<String> {
    let source = Source {
        id: SourceId("one".to_owned()),
        url: "https://example.org/catalog".to_owned(),
        enabled: true,
        reference: false,
    };
    let name = FileName::parse("catalog.xml").expect("name");
    let fixture = TrustFixture {
        source: &source,
        name: &name,
        file: b"<catalog/>",
        claims: Claims {
            serial: 3,
            expires: Some(2_000),
        },
        now: 1_000,
        proofs: &NoProofs,
    };
    run_trust(trust, &fixture)
        .failures()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[test]
fn an_object_that_follows_the_contract_passes() {
    assert_eq!(failures(&Honest), Vec::<String>::new());
}

#[test]
fn an_object_that_reads_a_lost_memory_as_first_contact_is_named() {
    let named = failures(&Forgetful);
    assert_eq!(named.len(), 1, "{named:?}");
    assert!(named[0].contains(UNREADABLE), "{named:?}");
}

#[test]
fn an_object_that_refuses_a_lost_memory_with_another_word_is_named() {
    let named = failures(&Muddled);
    assert_eq!(named.len(), 1, "{named:?}");
    assert!(named[0].contains(UNREADABLE), "{named:?}");
}

#[test]
fn an_object_that_refuses_everything_does_not_pass() {
    let named = failures(&Refuses);
    assert_eq!(named.len(), 1, "{named:?}");
    assert!(named[0].contains(FIRST_CONTACT), "{named:?}");
}
