//! The rows TC1-TC6 (cursor of a tree) against a small source, and the counter-proofs.
//!
//! Pattern: Fake Object (two roots with three children each, two given at once).
#![allow(clippy::unused_async_trait_impl)] // the generated server trait is async

use std::rc::Rc;

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_module::conformance::run_conformance;
use fs_kernel_module::{DeclaredCommand, DeclaredForm, FormSourceFixture, Sample, TreeCase};
use tokio::task::LocalSet;

#[derive(Clone, Copy, PartialEq)]
enum Broken {
    Nothing,
    AnyAsker,
    AnyRoot,
    AnyAsked,
    AnyText,
    StartsOver,
}

struct Source {
    asker: &'static str,
    broken: Broken,
}

impl form_source::Server for Source {
    async fn tree(
        self: Rc<Self>,
        p: form_source::TreeParams,
        mut r: form_source::TreeResults,
    ) -> Result<(), capnp::Error> {
        let ask = p.get()?.get_ask()?;
        let root = ask.get_root()?.to_str()?;
        let everything = ask.get_asked()?.get_everything();
        let after = ask.get_after()?.to_str()?;
        let mut from = 0;
        if !after.is_empty() {
            let parts: Vec<_> = after.split('|').collect();
            let fits = |at: usize, want: &str, lax: Broken| {
                parts.get(at) == Some(&want) || self.broken == lax
            };
            let readable = parts.len() == 3
                && fits(0, self.asker, Broken::AnyAsker)
                && fits(1, root, Broken::AnyRoot)
                && fits(2, &everything.to_string(), Broken::AnyAsked);
            if !readable && self.broken != Broken::AnyText {
                return Err(capnp::Error::failed(
                    "form-source-bad-arguments: not a cursor of this ask".into(),
                ));
            }
            if self.broken != Broken::StartsOver {
                from = 2;
            }
        }
        let mut node = r.get().init_root();
        node.set_id(root);
        let count: u32 = if from == 0 { 2 } else { 1 };
        let mut children = node.reborrow().init_children(count);
        for i in 0..count {
            children
                .reborrow()
                .get(i)
                .set_id(format!("{root}-{}", from + i).as_str());
        }
        if from == 0 {
            node.set_more(format!("{}|{root}|{everything}", self.asker).as_str());
        }
        Ok(())
    }
}

struct Fixture(Broken);

impl FormSourceFixture for Fixture {
    fn client(&self) -> form_source::Client {
        capnp_rpc::new_client(Source {
            asker: "owner",
            broken: self.0,
        })
    }
    fn forms(&self) -> Vec<DeclaredForm> {
        Vec::new()
    }
    fn commands(&self) -> Vec<DeclaredCommand> {
        Vec::new()
    }
    fn samples(&self) -> Vec<Sample> {
        Vec::new()
    }
    fn tree(&self) -> Option<TreeCase> {
        let asker = capnp_rpc::new_client(Source {
            asker: "other",
            broken: self.0,
        });
        Some(TreeCase::new("outline@1.0.0", "Note", "a", "b", asker))
    }
}

async fn red(broken: Broken) -> Vec<String> {
    LocalSet::new()
        .run_until(async { run_conformance(&Fixture(broken)).await })
        .await
        .failures()
        .iter()
        .filter(|f| f.starts_with("TC"))
        .map(ToString::to_string)
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn each_broken_source_turns_its_row_red_and_the_strict_one_none() {
    assert_eq!(red(Broken::Nothing).await, Vec::<String>::new());
    for (broken, row) in [
        (Broken::AnyAsker, "TC3 "),
        (Broken::AnyRoot, "TC4 "),
        (Broken::AnyAsked, "TC5 "),
        (Broken::AnyText, "TC6 "),
        (Broken::StartsOver, "TC2 "),
    ] {
        let failed = red(broken).await;
        assert!(
            failed.iter().any(|f| f.starts_with(row)),
            "{row}: {failed:#?}"
        );
    }
}
