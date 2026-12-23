//! The object model base contract (`fs_kernel_interfaces::object`): a node made of a record, and the grouping of a flat set.

use fs_kernel_interfaces::module::{HiddenField, HiddenReason, RecordView, Value};
use fs_kernel_interfaces::object::Node;

fn record(id: &str) -> RecordView {
    let mut record = RecordView::default();
    record.id = id.into();
    record.may = vec!["person.update".into()];
    record.values = vec![Value::new("scene.label", "Ada")];
    record.hidden = vec![HiddenField::new("scene.place", HiddenReason::Sensitive)];
    record
}

#[test]
fn the_node_of_a_record_is_what_the_read_door_gave_and_nothing_else() {
    let given = record("urn:uuid:1");
    let node = Node::of_record("Person", &given);
    assert_eq!(
        (node.id.as_str(), node.kind.as_str()),
        ("urn:uuid:1", "Person")
    );
    assert_eq!(node.values, given.values);
    assert_eq!(node.hidden, given.hidden);
    assert!(node.children.is_empty() && node.more.is_empty() && node.role.is_empty());
}

#[test]
fn a_grouping_is_no_object_and_never_goes_on() {
    let children: Vec<Node> = ["urn:uuid:1", "urn:uuid:2"]
        .iter()
        .map(|id| Node::of_record("Person", &record(id)))
        .collect();
    let group = Node::grouping("scene.group", children.clone());
    assert!(group.id.is_empty() && group.more.is_empty());
    assert!(group.values.is_empty() && group.hidden.is_empty());
    assert_eq!(group.kind, "scene.group");
    assert_eq!(group.children, children);
}
