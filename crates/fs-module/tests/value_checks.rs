//! Rule 22 with the checks as objects: a module's own check runs, an unknown word and a taken word fail.

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::object::Keyed;
use fs_kernel_module::conformance::run_conformance;
use fs_kernel_module::{
    DeclaredCommand, DeclaredForm, FakeSource, FormSourceFixture, Mode, Sample, ValueCheck,
    ValueField,
};
use tokio::task::LocalSet;

type Checks = fn() -> Vec<Box<dyn ValueCheck>>;

/// A check a module brings: its word and the one text it accepts (`None` = any).
struct Own(&'static str, Option<&'static str>);

impl Keyed for Own {
    fn key(&self) -> &str {
        self.0
    }
}

impl ValueCheck for Own {
    fn holds(&self, text: &str) -> bool {
        self.1.is_none_or(|only| only == text)
    }
}

struct Fixture {
    path: &'static str,
    check: &'static str,
    own: Checks,
}

impl FormSourceFixture for Fixture {
    fn client(&self) -> form_source::Client {
        FakeSource::client(Mode::Strict)
    }
    fn forms(&self) -> Vec<DeclaredForm> {
        FakeSource::forms()
    }
    fn commands(&self) -> Vec<DeclaredCommand> {
        Vec::new()
    }
    fn samples(&self) -> Vec<Sample> {
        Vec::new()
    }
    fn value_fields(&self) -> Vec<ValueField> {
        let form = "cards-in-columns@1.0.0";
        vec![ValueField::new(form, self.path, self.check)]
    }
    fn value_checks(&self) -> Vec<Box<dyn ValueCheck>> {
        (self.own)()
    }
}

async fn red(path: &'static str, check: &'static str, own: Checks) -> Vec<String> {
    let fx = Fixture { path, check, own };
    LocalSet::new()
        .run_until(async { run_conformance(&fx).await })
        .await
        .failures()
        .iter()
        .filter(|f| f.starts_with("22 "))
        .map(ToString::to_string)
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_module_brings_its_own_check() {
    let any: Checks = || vec![Box::new(Own("my-word", None))];
    assert_eq!(red("color", "my-word", any).await, Vec::<String>::new());
    let strict: Checks = || vec![Box::new(Own("my-word", Some("x")))];
    assert_eq!(red("color", "my-word", strict).await.len(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn an_unknown_word_fails() {
    assert_eq!(red("color", "my-word", Vec::new).await.len(), 1);
}

#[tokio::test(flavor = "current_thread")]
async fn a_shipped_word_is_never_replaced() {
    // The lax `color` of the fixture is refused; the shipped one still judges the field.
    let lax: Checks = || vec![Box::new(Own("color", None))];
    assert_eq!(red("color", "color", lax).await.len(), 1);
    assert_eq!(red("title", "color", lax).await.len(), 2);
}
