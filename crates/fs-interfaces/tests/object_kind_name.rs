//! The case list of `object::KindName` and `object::CheckedName` (0.7.0, #1 package 1). Bodies come with the implementation.

#[test]
#[ignore = "0.7.0 package 1: body"]
fn kind_name_keeps_a_good_name_as_written() {
    // `Person`, `Task`, `a`, `scene.mesh`, `A-b_c.1`, 64 bytes: accepted, `as_str` and `Display` give the same bytes.
    todo!()
}

#[test]
#[ignore = "0.7.0 package 1: body"]
fn kind_name_refuses_what_is_no_name() {
    // "" -> Empty; 65 bytes -> TooLong; " Person", "Person ", "1a", ".a", "-a", "a b", "a/b", "a\n", "a\0", "Persön" -> Character.
    todo!()
}

#[test]
#[ignore = "0.7.0 package 1: body"]
fn kind_names_differ_by_case() {
    // `Person` != `person`; a Router with a link for one answers `unknown-kind` for the other.
    todo!()
}

#[test]
#[ignore = "0.7.0 package 1: body"]
fn at_edge_refuses_without_repeating_the_text() {
    // `bad-arguments` 400; the detail does not contain the refused text.
    todo!()
}

#[test]
#[ignore = "0.7.0 package 1: body"]
fn kind_name_passes_the_kit_of_checked_names() {
    // `check_name::<KindName>` is empty (feature `conformance`); a broken double reports each rule of `NameFault`.
    todo!()
}

#[test]
#[ignore = "0.7.0 package 1: body"]
fn a_declaration_with_a_bad_object_word_is_refused_as_a_whole() {
    // `fs_module::declaration`: `object` empty or not a kind name -> `bad-arguments`, the command is named.
    todo!()
}
