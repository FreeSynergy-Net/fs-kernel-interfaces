//! The 23 rules of `module_v1` (`FormSource` level 1), runnable against any [`FormSourceFixture`](crate::FormSourceFixture).
//!
//! Pattern: Template Method (a fixed list of rules; the fixture supplies client, declared forms and valid calls). A rule the fixture
//! cannot set up is reported as skipped, never as passed. Rule 13 (the counter-proof: a fake that breaks a rule must turn red) is
//! the self test in `tests/selftest.rs`.
//!
//! Deviation (honest): no `fs-rpc` here, so an RPC exception is checked by "exception text contains `form-source-<kind>`".
//!
//! Behind the cargo feature `conformance`. It follows the ROWS, not semver: a new row is meant to break every fixture.

#![allow(clippy::many_single_char_names)]

mod css_names;
mod cx;
mod cx_level2;
mod cx_page;
mod pinned_rows;
mod rules_blob;
mod rules_errors;
mod rules_filter;
mod rules_kind;
mod rules_level2;
mod rules_limits;
mod rules_narrow;
mod rules_order;
mod rules_people_only;
mod rules_read;
mod rules_revision;
mod rules_rights;
mod rules_shape;
mod rules_tree;
mod rules_type;
mod rules_values;

mod run;
pub(crate) mod value_checks;

pub use fs_kernel_fixture_kit::Report;
pub use run::run_conformance;
