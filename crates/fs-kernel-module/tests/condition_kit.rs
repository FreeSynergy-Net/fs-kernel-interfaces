//! The kit row of a condition leaf (`check_leaf_maker`) against a strict maker and three careless ones.

use fs_kernel_interfaces::module::kinds;
use fs_kernel_interfaces::module::{Refusal, Value};
use fs_kernel_interfaces::object::{
    Answer, Answering, Bound, Condition, ConditionMaker, ConditionSpec, Dispatch, Keyed, Makers,
    Registry,
};
use fs_kernel_module::check_leaf_maker;
use fs_kernel_types::Utc;

struct Always;

impl Condition for Always {
    fn fulfilled<'a>(&'a self, _bus: &'a dyn Dispatch, _at: Utc) -> Answering<'a> {
        Box::pin(std::future::ready(Answer::Yes))
    }
}

/// A leaf `flag.set` with the one argument `name`; what it lets through carelessly is said by its fields.
#[derive(Default)]
struct Maker {
    takes_unknown: bool,
    takes_parts: bool,
    takes_twice: bool,
}

impl Keyed for Maker {
    fn key(&self) -> &'static str {
        "flag.set"
    }
}

impl ConditionMaker for Maker {
    fn make(&self, spec: &Bound, _makers: &dyn Makers) -> Result<Box<dyn Condition>, Refusal> {
        let bad = || Refusal::saying(&kinds::BAD_ARGUMENTS, "flag.set takes `name`, once");
        let names = spec.args().iter().filter(|a| a.path == "name").count();
        let others = spec.args().len() - names;
        let refused = names == 0
            || (names > 1 && !self.takes_twice)
            || (others > 0 && !self.takes_unknown)
            || (!spec.parts().is_empty() && !self.takes_parts);
        if refused {
            return Err(bad());
        }
        Ok(Box::new(Always))
    }
}

fn good() -> ConditionSpec {
    let mut s = ConditionSpec::default();
    s.kind = "flag.set".into();
    s.args = vec![Value::new("name", "x")];
    s
}

fn faults(maker: &Maker) -> Vec<String> {
    check_leaf_maker(maker, &good(), &Registry::new())
}

#[test]
fn a_strict_maker_is_green() {
    assert_eq!(faults(&Maker::default()), Vec::<String>::new());
}

#[test]
fn each_careless_maker_is_named() {
    let unknown = Maker {
        takes_unknown: true,
        ..Maker::default()
    };
    assert_eq!(faults(&unknown).len(), 1);
    assert!(faults(&unknown)[0].contains("does not take"));
    let parts = Maker {
        takes_parts: true,
        ..Maker::default()
    };
    assert!(faults(&parts)[0].contains("a part under a leaf"));
    let twice = Maker {
        takes_twice: true,
        ..Maker::default()
    };
    assert!(faults(&twice)[0].contains("twice"));
}

#[test]
fn a_maker_that_refuses_the_good_description_is_a_setup_fault() {
    let mut wrong = good();
    wrong.args.clear();
    let found = check_leaf_maker(&Maker::default(), &wrong, &Registry::new());
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("setup"));
}
