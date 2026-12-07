//! `add` is now `create` and `edit` is now `update` (07.12.2026). A method name is not on the wire, its ordinal is:
//! this holds the ordinals of `Comments` where they were. That the generated code equals the schema is
//! `generated_matches_official.rs`.

#[test]
fn the_methods_of_comments_keep_their_ordinals() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../schema/comments.capnp");
    let schema = std::fs::read_to_string(path).unwrap();
    let (_, interface) = schema.split_once("\ninterface Comments {").unwrap();
    let methods: Vec<(&str, &str)> = interface
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?, words.next()?))
        })
        .collect();
    assert_eq!(
        methods,
        [
            ("capabilities", "@0"),
            ("supportReport", "@1"),
            ("list", "@2"),
            ("create", "@3"),
            ("update", "@4"),
            ("delete", "@5"),
            ("subscribe", "@6"),
        ]
    );
}
