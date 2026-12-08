//! The contract `module_v1` of FreeSynergy: what a module service (planning, settings, ...) must do to be drawn and written by a
//! host. It is `FormSource` level 1 (`hello`, `page`, `blob`, `invoke`) with the rules written in `schema/formsource.capnp`.
//!
//! This crate has three parts: [`FormSourceFixture`] (what a service under test tells the suite), [`FakeSource`] (a small, complete
//! source with example data) and [`conformance`] (the 22 rules, run against any fixture; level 2 adds the rules L2-2 to L2-11, level 3 the filter rows W0-W10 and the tree cursor rows TC1-TC6). It does not depend on `fs-rpc`: an RPC
//! exception is checked by its text (`form-source-<kind>`); the full decoding of the problem is tested by the host.

mod commands_json;
mod condition_kit;
pub mod conformance;
mod declaration;
mod declared;
mod fake;
mod fake_core;
mod fake_core_ids;
mod fake_core_out;
mod fake_fixture;
mod fake_l2;
mod fake_l2_seat;
mod fake_l2_wire;
mod fake_l2_write;
mod fake_rows;
mod fake_rules;
mod fake_run;
mod fake_seat;
mod fake_server;
mod fake_values;
mod fixture;
mod param_field;
mod param_source;
mod people_only_case;
mod sets;
mod tree_case;

pub use commands_json::{CommandsJsonError, read_commands};
pub use condition_kit::check_leaf_maker;
pub use declaration::declaration;
pub use fake::{FakeSource, IMAGE, Mode, Refusal};
pub use fake_core::FakeCore;
pub use fake_fixture::FakeFixture;
pub use fake_rules::FakeRules;
pub use fixture::{
    Access, BlobSample, Choice, CommandKind, DeclaredCommand, DeclaredForm, FilterCase,
    FormSourceFixture, LaneCase, Ordered, Param, ParamKind, Sample, ValueField, ValueKind, Verify,
};
pub use param_field::{UnsaidField, check_param_fields};
pub use param_source::ParamSource;
pub use people_only_case::PeopleOnlyCase;
pub use sets::{Absent, DeclaredKind, JoinedSet, SetFault, check_sets, read_kinds};
pub use tree_case::TreeCase;
