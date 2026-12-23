//! A kind name at the edge of this contract. The form of the name itself is tested where it lives
//! (`fs_kernel_types::contract_name`).

use fs_kernel_interfaces::object::Keyed as _;

use fs_kernel_interfaces::object::{AtEdge, CheckedName, KIND_NAME_MAX, KindName};

#[test]
fn at_edge_keeps_a_good_name_as_written() {
    let longest = "a".repeat(KIND_NAME_MAX);
    for text in ["Person", "scene.mesh", longest.as_str()] {
        let name = KindName::at_edge(text).expect("a kind name");
        assert_eq!(name.as_str(), text);
    }
}

#[test]
fn at_edge_refuses_without_repeating_the_text() {
    let long = "Q".repeat(KIND_NAME_MAX + 1);
    for (text, problem) in [
        ("", "problem.empty"),
        (long.as_str(), "problem.too-long"),
        ("sEcret word", "problem.character"),
    ] {
        let no = KindName::at_edge(text).expect_err("no kind name");
        assert_eq!(
            (no.kind().key(), no.status().code()),
            ("bad-arguments", 400)
        );
        assert_eq!(no.detail(), format!("not a name: {problem}"));
    }
}

#[cfg(feature = "conformance")]
#[test]
fn the_check_of_checked_names_is_reachable_from_here() {
    use fs_kernel_interfaces::object::check_name;
    assert_eq!(check_name::<KindName>(&["Person"], &[]), []);
}
