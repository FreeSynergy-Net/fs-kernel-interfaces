//! CS-1: a `ConditionSpec` as flat pairs (command arguments, table rows) and back.

use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::{
    ConditionSpec, SPEC_ARGS_MAX, SPEC_DEPTH_MAX, SPEC_NODES_MAX, SPEC_TEXT_MAX,
};

fn leaf(kind: &str, args: &[(&str, &str)]) -> ConditionSpec {
    let mut s = ConditionSpec::default();
    s.kind = kind.into();
    s.args = args.iter().map(|(p, t)| Value::new(p, t)).collect();
    s
}

fn node(kind: &str, parts: Vec<ConditionSpec>) -> ConditionSpec {
    let mut s = leaf(kind, &[]);
    s.parts = parts;
    s
}

fn sample() -> ConditionSpec {
    node(
        "all",
        vec![
            leaf("answer.equals", &[("question", "q2"), ("value", "red")]),
            node("not", vec![leaf("answer.answered", &[("question", "q3")])]),
        ],
    )
}

fn pairs(list: &[(&str, &str)]) -> Vec<Value> {
    list.iter().map(|(p, t)| Value::new(p, t)).collect()
}

fn refused(list: &[(&str, &str)]) -> bool {
    ConditionSpec::from_args("c", &pairs(list)).is_err()
}

#[test]
fn the_names_say_the_tree() {
    let flat = sample().to_args("condition").expect("writes");
    let said: Vec<(&str, &str)> = flat
        .iter()
        .map(|v| (v.path.as_str(), v.text.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            ("condition.kind", "all"),
            ("condition.1.kind", "answer.equals"),
            ("condition.1.arg.question", "q2"),
            ("condition.1.arg.value", "red"),
            ("condition.2.kind", "not"),
            ("condition.2.1.kind", "answer.answered"),
            ("condition.2.1.arg.question", "q3"),
        ]
    );
}

#[test]
fn what_was_written_is_read_as_the_same_description() {
    for prefix in ["condition", "", "a.b"] {
        let flat = sample().to_args(prefix).expect("writes");
        assert_eq!(
            ConditionSpec::from_args(prefix, &flat).expect("reads"),
            Some(sample()),
            "{prefix:?}"
        );
    }
    // The pairs may come in any order, and the other arguments of the command are not looked at.
    let mut flat = sample().to_args("c").expect("writes");
    flat.reverse();
    flat.push(Value::new("title", "x"));
    flat.push(Value::new("cx.kind", "not ours"));
    let mut turned = sample();
    turned.parts[0].args.reverse(); // the parts are placed by number; arguments keep the order they came in
    assert_eq!(
        ConditionSpec::from_args("c", &flat).expect("reads"),
        Some(turned)
    );
    // An argument name may carry dots; a kind and a text are never read as names.
    let dotted = leaf("x.y", &[("min.value", "1.kind"), ("kind", "arg.z")]);
    let flat = dotted.to_args("c").expect("writes");
    assert_eq!(
        ConditionSpec::from_args("c", &flat).expect("reads"),
        Some(dotted)
    );
}

#[test]
fn no_pair_below_the_prefix_is_no_condition() {
    assert_eq!(
        ConditionSpec::from_args("c", &pairs(&[("title", "x"), ("cc.kind", "all")])),
        Ok(None)
    );
    assert_eq!(ConditionSpec::from_args("c", &[]), Ok(None));
}

#[test]
fn a_broken_description_is_refused_as_a_whole() {
    let good = [("c.kind", "all"), ("c.1.kind", "a"), ("c.2.kind", "b")];
    assert!(!refused(&good));
    for (why, broken) in [
        ("no kind at the root", vec![("c.1.kind", "a")]),
        ("empty kind", vec![("c.kind", " ")]),
        ("kind twice", vec![("c.kind", "a"), ("c.kind", "b")]),
        (
            "argument twice",
            vec![("c.kind", "a"), ("c.arg.x", "1"), ("c.arg.x", "2")],
        ),
        (
            "empty argument name",
            vec![("c.kind", "a"), ("c.arg.", "1")],
        ),
        (
            "says what it is about",
            vec![("c.kind", "a"), ("c.arg.about.person", "p")],
        ),
        (
            "about in a part",
            vec![
                ("c.kind", "not"),
                ("c.1.kind", "a"),
                ("c.1.arg.about.record", "r"),
            ],
        ),
        ("unknown name", vec![("c.kind", "a"), ("c.args.x", "1")]),
        (
            "unknown name in a part",
            vec![("c.kind", "all"), ("c.1.kind", "a"), ("c.1.type", "b")],
        ),
        (
            "a gap",
            vec![("c.kind", "all"), ("c.1.kind", "a"), ("c.3.kind", "b")],
        ),
        (
            "starts at 0",
            vec![("c.kind", "all"), ("c.0.kind", "a"), ("c.1.kind", "b")],
        ),
        ("starts at 2", vec![("c.kind", "all"), ("c.2.kind", "a")]),
        ("leading zero", vec![("c.kind", "all"), ("c.01.kind", "a")]),
        ("a sign", vec![("c.kind", "all"), ("c.+1.kind", "a")]),
        (
            "a part without a kind",
            vec![("c.kind", "all"), ("c.1.arg.x", "1")],
        ),
        ("a bare number", vec![("c.kind", "all"), ("c.1", "a")]),
    ] {
        assert!(refused(&broken), "{why}");
    }
}

fn chain(depth: usize) -> ConditionSpec {
    (1..depth).fold(leaf("a", &[]), |inner, _| node("not", vec![inner]))
}

#[test]
fn depth_nodes_and_arguments_are_bounded_both_ways() {
    let deep = chain(SPEC_DEPTH_MAX);
    let flat = deep.to_args("c").expect("the deepest allowed");
    assert_eq!(
        ConditionSpec::from_args("c", &flat).expect("reads"),
        Some(deep)
    );
    assert!(chain(SPEC_DEPTH_MAX + 1).to_args("c").is_err());
    // Read side alone: names nobody wrote with `to_args`.
    let mut too_deep = vec![("c.kind".to_owned(), "not".to_owned())];
    let mut at = "c.".to_owned();
    for _ in 0..SPEC_DEPTH_MAX {
        at.push_str("1.");
        too_deep.push((format!("{at}kind"), "not".to_owned()));
    }
    let too_deep: Vec<Value> = too_deep.iter().map(|(p, t)| Value::new(p, t)).collect();
    assert!(ConditionSpec::from_args("c", &too_deep).is_err());

    let wide = |n: usize| node("any", (0..n).map(|_| leaf("a", &[])).collect());
    assert!(wide(SPEC_NODES_MAX - 1).to_args("c").is_ok());
    assert!(wide(SPEC_NODES_MAX).to_args("c").is_err());
    let flat: Vec<Value> = std::iter::once(Value::new("c.kind", "any"))
        .chain((1..=SPEC_NODES_MAX).map(|n| Value::new(&format!("c.{n}.kind"), "a")))
        .collect();
    assert!(ConditionSpec::from_args("c", &flat).is_err());

    let with_args = |n: usize| {
        let mut s = leaf("a", &[]);
        s.args = (0..n).map(|i| Value::new(&format!("x{i}"), "1")).collect();
        s
    };
    assert!(with_args(SPEC_ARGS_MAX).to_args("c").is_ok());
    assert!(with_args(SPEC_ARGS_MAX + 1).to_args("c").is_err());
    let flat: Vec<Value> = std::iter::once(Value::new("c.kind", "a"))
        .chain((0..=SPEC_ARGS_MAX).map(|i| Value::new(&format!("c.arg.x{i}"), "1")))
        .collect();
    assert!(ConditionSpec::from_args("c", &flat).is_err());
}

#[test]
fn writing_refuses_what_reading_would_refuse() {
    assert!(leaf("", &[]).to_args("c").is_err());
    assert!(leaf("a", &[("x", "1"), ("x", "2")]).to_args("c").is_err());
    assert!(leaf("a", &[("", "1")]).to_args("c").is_err());
    assert!(leaf("a", &[("about.person", "p")]).to_args("c").is_err());
    assert!(
        node("all", vec![leaf("a", &[]), leaf(" ", &[])])
            .to_args("c")
            .is_err()
    );
    // What was read is unbound, so it can be asked about something.
    let read = ConditionSpec::from_args("c", &sample().to_args("c").expect("writes"))
        .expect("reads")
        .expect("some");
    assert!(!read.is_bound());
    assert!(
        read.about(&[Value::new("about.answered.q2", "yes")])
            .is_ok()
    );
}

#[test]
fn one_text_is_bounded_both_ways() {
    let fits = "x".repeat(SPEC_TEXT_MAX);
    let long = "x".repeat(SPEC_TEXT_MAX + 1);
    assert!(leaf(&fits, &[(&fits, &fits)]).to_args("c").is_ok());
    for spec in [
        leaf(&long, &[]),
        leaf("a", &[(&long, "1")]),
        leaf("a", &[("x", &long)]),
    ] {
        assert!(spec.to_args("c").is_err());
    }
    let name = format!("c.arg.{long}");
    for broken in [
        vec![("c.kind", long.as_str())],
        vec![("c.kind", "a"), (name.as_str(), "1")],
        vec![("c.kind", "a"), ("c.arg.x", long.as_str())],
    ] {
        assert!(refused(&broken));
    }
    assert!(!refused(&[
        ("c.kind", fits.as_str()),
        ("c.arg.x", fits.as_str())
    ]));
}
