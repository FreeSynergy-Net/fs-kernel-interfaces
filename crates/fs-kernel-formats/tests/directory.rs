//! A checked directory builds the graph; a refusal of the graph builds nothing.

use fs_kernel_formats::{
    AttachRefused, Capability, DirectorySource, FamilyKey, FormatNode, Limits, Merge, NodeKey,
    Order,
};
use fs_kernel_signing::fake::FakeVerifier;
use fs_kernel_signing::{CheckedName, Digest, Fingerprint, Purpose, Verified};
use fs_kernel_types::MediaType;

struct Source {
    proof: Verified,
    formats: Vec<FormatNode>,
}

fn fam(t: &str) -> FamilyKey {
    FamilyKey::new(t).unwrap()
}

fn node(key: &str, family: &str) -> FormatNode {
    FormatNode::new(NodeKey::new(key).unwrap(), vec![fam(family)])
        .with_media_types(vec![MediaType::new("text/markdown").unwrap()])
        .with_claims(&[Capability::Read])
}

fn source_for(purpose: &str, formats: Vec<FormatNode>) -> Source {
    // Only a verifier makes the proof; the fake one stands in for the reader's real one.
    let verifier = FakeVerifier::new(&["key-a"], &[]);
    let digest = Digest::parse(&"ab".repeat(32)).unwrap();
    let fingerprint = Fingerprint::parse(&"cd".repeat(20)).unwrap();
    Source {
        proof: Verified::by(
            &verifier,
            &Purpose::parse(purpose).unwrap(),
            digest,
            fingerprint,
        )
        .expect("a kind of signature"),
        formats,
    }
}

fn source(formats: Vec<FormatNode>) -> Source {
    source_for("catalog", formats)
}

fn catalog() -> Purpose {
    Purpose::parse("catalog").unwrap()
}

impl DirectorySource for Source {
    fn proof(&self) -> &Verified {
        &self.proof
    }
    fn families(&self) -> Vec<(FamilyKey, Vec<FamilyKey>)> {
        vec![(fam("media"), vec![]), (fam("text"), vec![fam("media")])]
    }
    fn formats(&self) -> Vec<FormatNode> {
        self.formats.clone()
    }
    fn order(&self) -> Order {
        Order::new(vec![NodeKey::new("fs-format-md").unwrap()])
    }
}

#[test]
fn a_checked_directory_builds_the_graph_and_carries_its_order() {
    let src = source(vec![node("fs-format-md", "text")]);
    let loaded = Merge::from_directory(&src, &catalog(), Limits::default()).unwrap();
    assert_eq!(loaded.graph.under(&fam("media"), Capability::Read).len(), 1);
    assert_eq!(loaded.order, src.order());
}

#[test]
fn a_format_under_no_family_of_the_directory_builds_nothing() {
    let src = source(vec![
        node("fs-format-md", "text"),
        node("fs-format-x", "linux-gnu"),
    ]);
    let refused = Merge::from_directory(&src, &catalog(), Limits::default()).unwrap_err();
    assert_eq!(refused, AttachRefused::NotAFamily("linux-gnu".to_owned()));
}

#[test]
fn a_proof_for_another_purpose_builds_nothing() {
    let src = source_for("package", vec![node("fs-format-md", "text")]);
    let refused = Merge::from_directory(&src, &catalog(), Limits::default()).unwrap_err();
    assert_eq!(
        refused,
        AttachRefused::WrongProof {
            expected: "catalog".to_owned(),
            found: "package".to_owned()
        }
    );
}
