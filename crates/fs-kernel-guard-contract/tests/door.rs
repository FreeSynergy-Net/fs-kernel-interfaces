//! The rows of the door against the fakes, and the one-way properties of the types.
//!
//! Pattern: Conformance run (the kit over its own fakes).

use fs_kernel_guard_contract::conformance::run_door_conformance;

#[test]
fn the_door_passes_every_row() {
    let report = run_door_conformance();
    assert!(report.failures().is_empty(), "{:#?}", report.failures());
    assert!(
        report.checked() >= 45,
        "only {} checks ran",
        report.checked()
    );
    assert!(report.skipped().is_empty(), "{:#?}", report.skipped());
}

#[test]
fn the_ready_adapter_reads_like_the_sync_registry() {
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    use fs_kernel_guard_contract::conformance::FakeRegistry;
    use fs_kernel_guard_contract::door::{GuardRegistry, GuardRegistryAsync, ReadyRegistry};

    let ready = ReadyRegistry(FakeRegistry::at(7, vec![]));
    let mut reading = std::pin::pin!(ready.revision_async());
    let Poll::Ready(got) = reading
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    else {
        panic!("a ready registry answers at once");
    };
    assert_eq!(got, ready.0.revision());
}
