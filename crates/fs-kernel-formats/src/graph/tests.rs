use super::{
    Assignments, AttachRefused, Capability as C, Choice, FamilyKey, FormatNode, Limits, Merge,
    NodeKey, Order,
};
use fs_kernel_types::MediaType;

fn fam(t: &str) -> FamilyKey {
    FamilyKey::new(t).unwrap()
}
fn key(t: &str) -> NodeKey {
    NodeKey::new(t).unwrap()
}
fn mt(t: &str) -> MediaType {
    MediaType::new(t).unwrap()
}
fn node(k: &str, under: &[&str], types: &[&str], claims: &[C]) -> FormatNode {
    FormatNode::new(key(k), under.iter().map(|f| fam(f)).collect())
        .with_media_types(types.iter().map(|t| mt(t)).collect())
        .with_claims(claims)
}

fn base() -> Merge {
    let mut m = Merge::start(Limits::default());
    m.family(&fam("media"), &[]).unwrap();
    m.family(&fam("picture"), &[fam("media")]).unwrap();
    m.family(&fam("text"), &[fam("media")]).unwrap();
    m.family(&fam("package"), &[]).unwrap();
    m
}

#[test]
fn painting_program_gets_the_picture_formats_that_read_and_write() {
    let mut m = base();
    m.attach(node(
        "fs-format-svg",
        &["picture"],
        &["image/svg+xml"],
        &[C::Read, C::Write],
    ))
    .unwrap();
    m.attach(node(
        "fs-format-gif",
        &["picture"],
        &["image/gif"],
        &[C::Read],
    ))
    .unwrap();
    m.attach(node(
        "fs-format-md",
        &["text"],
        &["text/markdown"],
        &[C::Read, C::Write],
    ))
    .unwrap();
    let g = m.finish();
    let both: Vec<_> = g
        .under(&fam("picture"), C::Read)
        .into_iter()
        .filter(|n| n.claims.contains(&C::Write))
        .collect();
    assert_eq!(both.len(), 1);
    assert_eq!(both[0].key.as_str(), "fs-format-svg");
    // under a parent family it counts too
    assert_eq!(g.under(&fam("media"), C::Read).len(), 3);
    assert_eq!(g.under(&fam("nope"), C::Read).len(), 0);
}

#[test]
fn a_format_names_only_existing_families() {
    let mut m = base();
    // Row 1: an OS family or an object kind is not a family of this graph.
    for foreign in ["linux-gnu", "person"] {
        assert_eq!(
            m.attach(node("fs-format-x", &[foreign], &[], &[C::Read]))
                .unwrap_err(),
            AttachRefused::NotAFamily(foreign.to_owned())
        );
    }
    // Row 2: a format never creates a family; a node key is not a family either.
    m.attach(node("fs-format-a", &["picture"], &[], &[C::Read]))
        .unwrap();
    assert_eq!(
        m.attach(node("fs-format-b", &["fs-format-a"], &[], &[C::Read]))
            .unwrap_err(),
        AttachRefused::NotAFamily("fs-format-a".to_owned())
    );
    assert_eq!(
        m.attach(node("fs-format-c", &[], &[], &[C::Read]))
            .unwrap_err(),
        AttachRefused::NoFamily("fs-format-c".to_owned())
    );
}

#[test]
fn a_node_cannot_take_the_key_of_a_family() {
    let mut m = base();
    assert!(matches!(
        m.attach(node("picture", &["media"], &[], &[C::Read]))
            .unwrap_err(),
        AttachRefused::Graph(_)
    ));
}

#[test]
fn a_wildcard_media_type_cannot_even_be_built() {
    for t in ["*/*", "image/*", "*"] {
        assert!(MediaType::new(t).is_none(), "{t}");
    }
}

#[test]
fn a_format_that_claims_too_many_media_types_is_refused() {
    let mut m = Merge::start(Limits {
        max_media_types: 2,
        ..Limits::default()
    });
    m.family(&fam("text"), &[]).unwrap();
    let greedy = node(
        "greedy",
        &["text"],
        &["text/a", "text/b", "text/c"],
        &[C::Read],
    );
    assert_eq!(
        m.attach(greedy).unwrap_err(),
        AttachRefused::TooManyMediaTypes("greedy".to_owned())
    );
}

#[test]
fn an_assignment_beats_a_claim_and_a_claim_never_takes_over() {
    let mut m = base();
    m.attach(node(
        "fs-format-md-tasks",
        &["text"],
        &["text/markdown"],
        &[C::Read, C::Write],
    ))
    .unwrap();
    m.attach(node(
        "fs-format-md",
        &["text"],
        &["text/markdown"],
        &[C::Read, C::Write],
    ))
    .unwrap();
    let g = m.finish();
    let t = mt("text/markdown");
    // Nobody set: ambiguous, never a silent pick.
    assert!(
        matches!(g.choose(&t, C::Read, &Order::default(), &Assignments::default()), Choice::Ambiguous(v) if v.len() == 2)
    );
    // An order picks.
    let order = Order::new(vec![key("fs-format-md")]);
    assert!(
        matches!(g.choose(&t, C::Read, &order, &Assignments::default()), Choice::One(n) if n.key.as_str() == "fs-format-md")
    );
    // An assignment wins over the order.
    let mut set = Assignments::default();
    set.set(&t, key("fs-format-md-tasks"));
    assert!(
        matches!(g.choose(&t, C::Read, &order, &set), Choice::One(n) if n.key.as_str() == "fs-format-md-tasks")
    );
}

#[test]
fn an_assigned_format_that_does_not_claim_it_falls_to_nobody() {
    let mut m = base();
    m.attach(node("fs-format-a", &["text"], &["text/plain"], &[C::Read]))
        .unwrap();
    m.attach(node(
        "fs-format-b",
        &["text"],
        &["text/plain"],
        &[C::Read, C::Write],
    ))
    .unwrap();
    let g = m.finish();
    let mut set = Assignments::default();
    set.set(&mt("text/plain"), key("fs-format-a"));
    assert_eq!(
        g.choose(&mt("text/plain"), C::Write, &Order::default(), &set),
        Choice::None
    );
}

#[test]
fn an_unknown_media_type_has_no_candidate() {
    let g = base().finish();
    assert_eq!(
        g.choose(
            &mt("text/none"),
            C::Read,
            &Order::default(),
            &Assignments::default()
        ),
        Choice::None
    );
}

#[test]
fn a_spec_becomes_a_node_with_its_families_and_its_claims() {
    use crate::FormatSpec;
    let mut spec = FormatSpec::new(mt("image/svg+xml"))
        .under(fam("picture"))
        .under(fam("picture"));
    spec.reads = true;
    spec.writes = true;
    assert_eq!(spec.families.len(), 1, "the same family twice is one");
    let mut m = base();
    m.attach(spec.to_node(key("fs-format-svg"))).unwrap();
    let g = m.finish();
    assert_eq!(g.under(&fam("picture"), C::Write).len(), 1);
    // a spec with no family does not attach
    let bare = FormatSpec::new(mt("image/gif")).to_node(key("fs-format-gif"));
    assert_eq!(
        base().attach(bare).unwrap_err(),
        AttachRefused::NoFamily("fs-format-gif".to_owned())
    );
}
