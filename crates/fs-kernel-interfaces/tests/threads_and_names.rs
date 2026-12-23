//! IB-4 / W-25: the pure registry traits cross threads, and the type behind `Channel::writes` has a name outside.
#![allow(clippy::unwrap_used)]

use fs_kernel_interfaces::forms::{Write, catalog};
use fs_kernel_interfaces::object::{ConditionMaker, Registry, Renderer};

fn crosses_threads<T: Send + Sync + ?Sized>() {}

#[test]
fn renderer_and_condition_maker_cross_threads() {
    crosses_threads::<dyn Renderer>();
    crosses_threads::<dyn ConditionMaker>();
    crosses_threads::<Registry<dyn ConditionMaker>>();
}

#[test]
fn a_write_entry_can_be_named() {
    let named: Vec<&Write> = catalog()
        .iter()
        .flat_map(|form| &form.channels)
        .flat_map(|channel| channel.writes.iter().flatten())
        .collect();
    assert_ne!(named.len(), 0);
}
