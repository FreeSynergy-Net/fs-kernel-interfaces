//! The generic kind graph: several parents, no cycle, bounds as data, pure queries; every refusal changes nothing.
//!
//! Pattern: Test fixture (a marker type `Test` as the source of the graph; each test builds a small graph and asks one question).

use super::{Bounds, Graph, GraphRefused};

struct Test;

fn picture() -> Graph<Test> {
    let mut g = Graph::<Test>::default();
    g.add("media", &[]).unwrap();
    g.add("picture", &["media"]).unwrap();
    g.add("vector", &["picture"]).unwrap();
    g.add("document", &["media"]).unwrap();
    g.add("svg", &["vector", "document"]).unwrap();
    g
}

#[test]
fn queries_walk_several_parents_once_each() {
    let g = picture();
    assert_eq!(
        g.ancestors("svg"),
        ["vector", "document", "picture", "media"]
    );
    assert_eq!(
        g.descendants("media"),
        ["document", "picture", "svg", "vector"]
    );
    assert!(g.is_under("svg", "media"));
    assert!(g.is_under("svg", "svg"));
    assert!(!g.is_under("picture", "svg"));
}

#[test]
fn unknown_keys_answer_empty_or_false() {
    let g = picture();
    assert_eq!(g.ancestors("nope"), Vec::<String>::new());
    assert_eq!(g.descendants("nope"), Vec::<String>::new());
    assert!(!g.is_under("nope", "media"));
    assert!(!g.is_under("svg", "nope"));
}

#[test]
fn add_refuses_and_changes_nothing() {
    let mut g = picture();
    let n = g.len();
    assert_eq!(g.add("", &[]), Err(GraphRefused::EmptyKey));
    assert_eq!(g.add("svg", &[]), Err(GraphRefused::Taken("svg".into())));
    assert_eq!(
        g.add("x", &["ghost"]),
        Err(GraphRefused::UnknownParent("ghost".into()))
    );
    assert_eq!(
        g.add("x", &["media", "media"]),
        Err(GraphRefused::BadParents("x".into()))
    );
    assert_eq!(
        g.add("x", &["x"]),
        Err(GraphRefused::BadParents("x".into()))
    );
    assert_eq!(g.len(), n);
}

#[test]
fn attach_refuses_a_cycle() {
    let mut g = picture();
    assert_eq!(
        g.attach("media", "svg"),
        Err(GraphRefused::Cycle("media".into()))
    );
    assert_eq!(
        g.attach("picture", "picture"),
        Err(GraphRefused::BadParents("picture".into()))
    );
    assert!(g.attach("picture", "document").is_ok());
    assert_eq!(g.parents("picture"), ["media", "document"]);
}

#[test]
fn bounds_are_data() {
    let mut g = Graph::<Test>::new(Bounds {
        max_nodes: 3,
        max_parents: 1,
        max_depth: 2,
    });
    g.add("a", &[]).unwrap();
    g.add("b", &["a"]).unwrap();
    assert_eq!(g.add("c", &["b"]), Err(GraphRefused::TooDeep("c".into())));
    g.add("d", &["a"]).unwrap();
    assert_eq!(g.add("e", &["a"]), Err(GraphRefused::TooManyNodes));
    let mut h = Graph::<Test>::new(Bounds {
        max_nodes: 9,
        max_parents: 1,
        max_depth: 9,
    });
    h.add("a", &[]).unwrap();
    h.add("b", &[]).unwrap();
    assert_eq!(
        h.add("c", &["a", "b"]),
        Err(GraphRefused::TooManyParents("c".into()))
    );
}

#[test]
fn attach_respects_depth_below_the_node() {
    let mut g = Graph::<Test>::new(Bounds {
        max_nodes: 9,
        max_parents: 4,
        max_depth: 3,
    });
    g.add("a", &[]).unwrap();
    g.add("b", &["a"]).unwrap();
    g.add("c", &[]).unwrap();
    g.add("d", &["c"]).unwrap();
    // c -> under b gives d depth 4 (a, b, c, d)
    assert_eq!(g.attach("c", "b"), Err(GraphRefused::TooDeep("c".into())));
}
