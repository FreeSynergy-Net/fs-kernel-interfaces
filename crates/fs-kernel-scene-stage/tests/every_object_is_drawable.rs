//! The three promises of the renderer: every object is drawable, what is not given is not shown, a graph ends.

use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::{CheckedName, CommandKey, KindName};
use fs_kernel_interfaces::object::{Node, Renderer};
use fs_kernel_scene_stage::vocabulary::{field, kind, signal};
use fs_kernel_scene_stage::{OnSignal, Scene3d, Signal};

/// The kind `word`, checked.
fn kn(word: &str) -> KindName {
    KindName::parse(word).expect("a kind name")
}

fn value<'a>(node: &'a Node, path: &str) -> Option<&'a str> {
    node.values
        .iter()
        .find(|v| v.path == path)
        .map(|v| v.text.as_str())
}

#[test]
fn an_object_without_scene_fields_is_a_labelled_marker() {
    let mut person = Node::new("Person", "p1");
    person.values.push(Value::new("name", "Ada"));
    person.values.push(Value::new("email", "not for the scene"));
    let scene = Scene3d.render(&person).expect("renders");
    assert_eq!(scene.kind, kind::MARKER);
    assert_eq!(value(&scene, field::LABEL), Some("Ada"));
    assert_eq!(value(&scene, field::OF), Some("Person"));
    assert_eq!(value(&scene, "email"), None);
}

#[test]
fn a_given_model_is_shown_and_a_second_visit_is_skipped() {
    let mut piece = Node::new("ChessPiece", "c1");
    piece.values.push(Value::new(field::MODEL, "m7"));
    piece
        .values
        .push(Value::new(field::PLACE, "0 0 0 0 0 0 1 1 1 1"));
    let mut board = Node::new("ChessGame", "g1");
    board.values.push(Value::new(field::KIND, kind::GROUP));
    board.children = vec![piece.clone(), piece];
    let scene = Scene3d.render(&board).expect("renders");
    assert_eq!(scene.kind, kind::GROUP);
    assert_eq!(scene.children.len(), 1);
    assert_eq!(scene.children[0].kind, kind::MODEL);
}

#[test]
fn a_signal_becomes_the_command_of_the_form_line() {
    let line = OnSignal {
        signal: signal::PICKED.into(),
        of: kn("ChessPiece"),
        activity: "Update".into(),
        command: CommandKey::parse("piece.select").expect("a command key"),
    };
    let picked = Signal {
        key: signal::PICKED.into(),
        node: "c1".into(),
        of: "ChessPiece".into(),
        ..Signal::default()
    };
    let command = line.command_for(&picked).expect("matches");
    assert_eq!(command.kind, kn("ChessPiece"));
    assert_eq!(command.what.command, "piece.select");
    assert_eq!(command.what.record.as_deref(), Some("c1"));
    let other = Signal {
        of: "Person".into(),
        ..picked
    };
    assert!(line.command_for(&other).is_none());
}

#[test]
fn a_camera_gets_no_label_unless_the_module_gives_one() {
    let mut camera = Node::new("Camera", "cam");
    camera.values.push(Value::new(field::KIND, kind::CAMERA));
    camera.values.push(Value::new("name", "Main"));
    let scene = Scene3d.render(&camera).expect("renders");
    assert_eq!(scene.kind, kind::CAMERA);
    assert_eq!(value(&scene, field::LABEL), None);
}
