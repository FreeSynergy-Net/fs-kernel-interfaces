//! Pattern: Template method (a fixed list of rules, each one checked on the tree the renderer under test gives) - the kit row
//! "every kind, value and word a renderer emits is declared in its contract". Test equipment: only with the feature `conformance`.

use super::{RendererContract, ValueWord};
use crate::module::Value;
use crate::object::{KindName, Node, Renderer};
use fs_kernel_decision::Decide;
use fs_kernel_fixture_kit::Report;
use fs_kernel_types::CheckedName;

fn walk(contract: &RendererContract, node: &Node, r: &mut Report) {
    let rule = KindName::parse(&node.kind)
        .ok()
        .and_then(|n| contract.kind(&n));
    r.ensure(
        rule.is_some(),
        "contract.kind: every kind the renderer emits is declared in its contract",
    );
    if let Some(rule) = rule {
        for Value { path, text, .. } in &node.values {
            let known = crate::object::renderer_contract::ValuePath::parse(path)
                .ok()
                .and_then(|p| rule.value(&p));
            r.ensure(
                known.is_some(),
                "contract.path: every value path of a node is declared for its kind",
            );
            if let Some(known) = known {
                r.ensure(
                    known.decide(&ValueWord::new(text)).granted().is_some(),
                    "contract.word: a word value is one of the words the contract lists",
                );
            }
        }
    }
    for child in &node.children {
        walk(contract, child, r);
    }
}

/// Render every tree of `inputs` with `renderer` and check the answer against `contract`: the `key` equals the contract's
/// renderer, every node kind, every value path (for its kind) and every word value is declared. A tree the renderer refuses
/// (`unsupported`) is skipped, never passed. Sample inputs must make the renderer emit at least one node.
pub fn run_renderer_contract(
    contract: &RendererContract,
    renderer: &dyn Renderer,
    inputs: &[Node],
) -> Report {
    let mut r = Report::default();
    r.ensure(
        contract.renderer().is_key_of(renderer),
        "contract.key: the renderer carries the key its contract names",
    );
    r.ensure(
        !inputs.is_empty(),
        "contract.world: the kit was given a tree to render",
    );
    let mut served = 0_usize;
    for input in inputs {
        match renderer.render(input) {
            Ok(out) => {
                served += 1;
                walk(contract, &out, &mut r);
            }
            Err(_) => r.skip("contract.render: the renderer refused a tree of the sample"),
        }
    }
    r.ensure(
        served > 0 || inputs.is_empty(),
        "contract.render: the renderer served at least one tree of the sample (all refused proves nothing)",
    );
    r
}
