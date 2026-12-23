//! Rows NA1-NA5 (`narrowToAi`) against a small fake server that narrows, and the counter-proofs: a server that lets a narrowed
//! client go back to the wide seat, or that answers a wider client, turns the rows red.
//!
//! Pattern: Fake Object (a source with a wide seat and a narrowed seat).

mod common;

use std::rc::Rc;

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_module::conformance::{Report, run_conformance};
use fs_kernel_module::{DeclaredCommand, DeclaredForm, FormSourceFixture, NarrowCase, Sample};
use tokio::task::LocalSet;

const FORM: &str = "tiles@1.1.0";
const WIDE: [&str; 3] = ["a", "b", "c"];

#[derive(Clone, Copy, PartialEq)]
enum Fault {
    None,
    /// A narrowed client answers the WIDE seat when narrowed again.
    GoesBack,
    /// A narrowed client accepts any other name.
    AcceptsAnyName,
    /// The narrowed seat sees everything (narrowing does nothing).
    NotNarrower,
    /// Narrowing swaps the seat of the connection that asked.
    Swaps,
}

/// `seat`: `None` = the wide seat; `Some(name)` = narrowed to that AI name.
struct Source {
    seat: std::cell::RefCell<Option<String>>,
    fault: Fault,
}

fn client(seat: Option<&str>, fault: Fault) -> form_source::Client {
    capnp_rpc::new_client(Source {
        seat: std::cell::RefCell::new(seat.map(Into::into)),
        fault,
    })
}

#[allow(clippy::unused_async_trait_impl)] // the trait is async; this source answers at once
impl form_source::Server for Source {
    async fn page(
        self: Rc<Self>,
        _: form_source::PageParams,
        mut r: form_source::PageResults,
    ) -> Result<(), capnp::Error> {
        let narrowed = self.seat.borrow().is_some() && self.fault != Fault::NotNarrower;
        let shown: &[&str] = if narrowed { &WIDE[..1] } else { &WIDE };
        let mut records = r
            .get()
            .init_page()
            .init_records(u32::try_from(shown.len()).unwrap_or(0));
        for (at, id) in (0u32..).zip(shown) {
            records.reborrow().get(at).set_id(*id);
        }
        Ok(())
    }

    async fn narrow_to_ai(
        self: Rc<Self>,
        p: form_source::NarrowToAiParams,
        mut r: form_source::NarrowToAiResults,
    ) -> Result<(), capnp::Error> {
        let name = p.get()?.get_name()?.to_str()?.to_owned();
        let current = self.seat.borrow().clone();
        let out = match current {
            None => {
                if self.fault == Fault::Swaps {
                    *self.seat.borrow_mut() = Some(name.clone());
                }
                client(Some(&name), self.fault)
            }
            Some(own) if own == name => client(Some(&name), self.fault),
            Some(_) if self.fault == Fault::GoesBack => client(None, self.fault),
            Some(_) if self.fault == Fault::AcceptsAnyName => client(Some(&name), self.fault),
            Some(_) => return Err(capnp::Error::failed("form-source-forbidden".into())),
        };
        r.get().set_client(out);
        Ok(())
    }
}

struct Fixture(Fault);

impl FormSourceFixture for Fixture {
    fn client(&self) -> form_source::Client {
        client(None, self.0)
    }
    fn forms(&self) -> Vec<DeclaredForm> {
        vec![DeclaredForm::new(FORM, ["label"])]
    }
    fn commands(&self) -> Vec<DeclaredCommand> {
        Vec::new()
    }
    fn samples(&self) -> Vec<Sample> {
        Vec::new()
    }
    fn narrowing(&self) -> Option<NarrowCase> {
        Some(NarrowCase::new("helper-1", "helper-2", FORM))
    }
}

async fn run(fault: Fault) -> Report {
    LocalSet::new()
        .run_until(async { run_conformance(&Fixture(fault)).await })
        .await
}

fn na(report: &Report) -> Vec<String> {
    report
        .failures()
        .iter()
        .filter(|f| f.starts_with("NA"))
        .map(ToString::to_string)
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_server_that_narrows_passes_all_rows() {
    let r = run(Fault::None).await;
    assert!(na(&r).is_empty(), "{:#?}", na(&r));
    assert!(r.skipped().iter().all(|s| !s.starts_with("NA")));
}

#[tokio::test(flavor = "current_thread")]
async fn no_way_back_to_the_wide_seat() {
    let r = run(Fault::GoesBack).await;
    let seen = na(&r);
    assert!(seen.iter().any(|f| f.starts_with("NA4")), "{seen:#?}");
}

#[tokio::test(flavor = "current_thread")]
async fn another_name_on_a_narrowed_client_is_refused() {
    let r = run(Fault::AcceptsAnyName).await;
    assert!(na(&r).iter().any(|f| f.starts_with("NA4")), "{:#?}", na(&r));
}

#[tokio::test(flavor = "current_thread")]
async fn narrowing_that_does_not_narrow_is_red() {
    let r = run(Fault::NotNarrower).await;
    assert!(na(&r).iter().any(|f| f.starts_with("NA2")), "{:#?}", na(&r));
}

#[tokio::test(flavor = "current_thread")]
async fn swapping_the_seat_of_the_asking_connection_is_red() {
    let r = run(Fault::Swaps).await;
    assert!(na(&r).iter().any(|f| f.starts_with("NA5")), "{:#?}", na(&r));
}

#[tokio::test(flavor = "current_thread")]
async fn a_fixture_that_does_not_declare_it_skips_the_rows() {
    // The existing fake does not support it: skipped, never green, nothing red.
    let r = LocalSet::new()
        .run_until(common::run(fs_kernel_module::Mode::Strict, true, 1))
        .await;
    assert!(r.skipped().iter().any(|s| s.starts_with("NA1-NA5")));
    assert_eq!(na(&r), Vec::<String>::new());
}
