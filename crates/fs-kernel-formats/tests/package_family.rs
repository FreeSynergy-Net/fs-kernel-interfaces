//! The family `package` of the format graph with the three package formats as test-only nodes (the file-reading side only; the system
//! side stays `PackageSystem`). There is no format crate for them yet, so the nodes are written here, once, as data; the names of the
//! family and of the keys are in the helpers below so a rename is one line.

use fs_kernel_formats::{AttachRefused, Capability, FamilyKey, FormatNode, Limits, Merge, NodeKey};
use fs_kernel_types::MediaType;

const FAMILY: &str = "package";

fn family() -> FamilyKey {
    FamilyKey::new(FAMILY).unwrap()
}

fn node(key: &str, media_type: &str) -> FormatNode {
    FormatNode::new(NodeKey::new(key).unwrap(), vec![family()])
        .with_media_types(vec![MediaType::new(media_type).unwrap()])
        .with_claims(&[Capability::Read, Capability::Detect])
}

fn nodes() -> [FormatNode; 3] {
    [
        node("fs-format-rpm", "application/x-rpm"),
        node("fs-format-deb", "application/vnd.debian.binary-package"),
        node("fs-format-targz", "application/gzip"),
    ]
}

fn graph() -> fs_kernel_formats::FormatGraph {
    let mut merge = Merge::start(Limits::default());
    merge.family(&family(), &[]).unwrap();
    for one in nodes() {
        merge.attach(one).unwrap();
    }
    merge.finish()
}

#[test]
fn the_three_package_formats_hang_under_the_family_and_read() {
    let graph = graph();
    assert_eq!(graph.under(&family(), Capability::Read).len(), 3);
    assert_eq!(graph.under(&family(), Capability::Detect).len(), 3);
    // reading a package file is not writing one: no writer is offered
    assert_eq!(graph.under(&family(), Capability::Write).len(), 0);
}

#[test]
fn a_media_type_finds_exactly_its_format() {
    let graph = graph();
    for (key, media_type) in [
        ("fs-format-rpm", "application/x-rpm"),
        ("fs-format-deb", "application/vnd.debian.binary-package"),
        ("fs-format-targz", "application/gzip"),
    ] {
        let found = graph.for_media_type(&MediaType::new(media_type).unwrap(), Capability::Read);
        assert_eq!(found.len(), 1, "{media_type}");
        assert_eq!(found[0].key.as_str(), key);
    }
    let unknown = MediaType::new("application/x-nothing").unwrap();
    assert_eq!(graph.for_media_type(&unknown, Capability::Read).len(), 0);
}

#[test]
fn an_operating_system_family_is_no_parent_of_a_format() {
    // the OS families (linux, linux-fedora) belong to another graph: a format that names one is refused
    let mut merge = Merge::start(Limits::default());
    merge.family(&family(), &[]).unwrap();
    let bad = FormatNode::new(
        NodeKey::new("fs-format-rpm").unwrap(),
        vec![FamilyKey::new("linux-fedora").unwrap()],
    );
    assert!(matches!(
        merge.attach(bad).unwrap_err(),
        AttachRefused::NotAFamily(_)
    ));
}
