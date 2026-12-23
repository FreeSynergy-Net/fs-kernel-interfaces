//! The kit row `run_renderer_contract`: a fake `gantt` renderer passes, and each mutant that emits something the contract does not
//! declare is caught.
//!
//! Pattern: Decorator (a renderer around the fake that breaks one thing) + Strategy (each mutant is a `Fault`).

use fs_kernel_interfaces::module::{Refusal, Value};
use fs_kernel_interfaces::object::renderer_contract::{gantt, run_renderer_contract};
use fs_kernel_interfaces::object::{Keyed, Node, Renderer};

#[derive(Clone, Copy)]
enum Fault {
    None,
    WrongKey,
    UndeclaredKind,
    UndeclaredPath,
    PathOfAnotherKind,
    UnknownWord,
    Refuses,
}

struct FakeGantt(Fault);

impl Keyed for FakeGantt {
    fn key(&self) -> &str {
        if matches!(self.0, Fault::WrongKey) {
            "gant"
        } else {
            "gantt"
        }
    }
}

impl Renderer for FakeGantt {
    #[allow(clippy::result_large_err)]
    fn render(&self, _tree: &Node) -> Result<Node, Refusal> {
        if matches!(self.0, Fault::Refuses) {
            return Err(Refusal::forbidden("no"));
        }
        let mut bar = Node::new("gantt.bar", "");
        bar.values = vec![
            Value::new("start", "2026-12-15T08:00:00Z"),
            Value::new("critical", "true"),
        ];
        let mut row = Node::new("gantt.row", "t1");
        row.values = vec![Value::new("title", "Build")];
        let mut doubt = Node::new("gantt.doubt", "");
        doubt.values = vec![Value::new("what", "no-duration")];
        let mut edge = Node::new("gantt.edge", "");
        edge.values = vec![
            Value::new("relation", "FINISHTOSTART"),
            Value::new("gap", "-PT1H"),
        ];
        match self.0 {
            Fault::UndeclaredKind => bar.kind = "gantt.lane".into(),
            Fault::UndeclaredPath => bar.values.push(Value::new("lane", "ann")),
            Fault::PathOfAnotherKind => bar.values.push(Value::new("title", "x")),
            Fault::UnknownWord => edge.values[0] = Value::new("relation", "FS"),
            Fault::None | Fault::WrongKey | Fault::Refuses => {}
        }
        row.children = vec![bar];
        let mut other = Node::new("gantt.row", "t2");
        other.children = vec![doubt];
        Ok(Node::grouping("gantt.chart", vec![row, other, edge]))
    }
}

fn run(fault: Fault) -> fs_kernel_fixture_kit::Report {
    run_renderer_contract(gantt(), &FakeGantt(fault), &[Node::new("task", "t1")])
}

fn red(r: &fs_kernel_fixture_kit::Report) -> bool {
    !r.failures().is_empty()
}

fn caught(fault: Fault) -> bool {
    red(&run(fault))
}

#[test]
fn a_renderer_that_emits_only_declared_words_is_green() {
    let report = run(Fault::None);
    assert!(report.failures().is_empty(), "{:?}", report.failures());
    assert!(
        report.checked() > 10,
        "the kit checked the nodes it was given"
    );
}

#[test]
fn a_wrong_key_is_caught() {
    assert!(caught(Fault::WrongKey));
}

#[test]
fn an_undeclared_kind_is_caught() {
    assert!(caught(Fault::UndeclaredKind));
}

#[test]
fn an_undeclared_value_path_is_caught() {
    assert!(caught(Fault::UndeclaredPath));
}

#[test]
fn a_path_that_belongs_to_another_kind_is_caught() {
    assert!(caught(Fault::PathOfAnotherKind));
}

#[test]
fn a_word_the_contract_does_not_list_is_caught() {
    assert!(caught(Fault::UnknownWord));
}

#[test]
fn a_kit_given_no_tree_is_not_green() {
    let r = run_renderer_contract(gantt(), &FakeGantt(Fault::None), &[]);
    assert!(red(&r));
}

#[test]
fn a_renderer_that_refuses_every_tree_is_not_green() {
    assert!(caught(Fault::Refuses));
}
