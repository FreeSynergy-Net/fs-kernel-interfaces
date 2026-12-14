//! The capability list (ADR 0068): the document module's topic and command keys are on it (own file: tests/capabilities.rs is at the file-size limit).
use fs_kernel_interfaces::capabilities::{self, name};

#[test]
fn the_document_commands_are_on_the_list_as_stable() {
    assert!(capabilities::is_known("document"));
    for (constant, key) in [
        (name::DOCUMENT_LIST, "document.list"),
        (name::DOCUMENT_GET, "document.get"),
        (name::DOCUMENT_CREATE, "document.create"),
        (name::DOCUMENT_EDIT, "document.edit"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}
