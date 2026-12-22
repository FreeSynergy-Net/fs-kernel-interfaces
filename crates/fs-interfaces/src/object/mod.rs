//! The object model base contract: the small parent of all objects, commands, the link, conditions and the tree.
//!
//! Pattern: Command + Proxy + Registry - an object is addressed, never called: a function is a [`Command`] (an AS2 activity in the
//! envelope), sent through ONE [`Dispatch`] that is the same whether the module is linked into the process or runs behind a socket
//! (link mode). Variants (commands, conditions, renderers, links, OS backends) are objects in a [`Registry`], never arms of a `match`.
//! Deviation: nothing here replaces `FormSource`/[`ModuleCore`](crate::module::ModuleCore)/`fs_rpc::Guarded`; this is their
//! caller-side face and their object-shaped inside. The order check -> change -> record -> report stays ONCE in `Guarded`, in both
//! link modes.
//!
//! What is deliberately NOT here: the kind descriptions (`fs_kernel_types::TypeRegistry`, name -> fields and commands), the store
//! (`fs-objects`), the runtime (`fs-rpc`), drawing (components). This crate stays free of tokio and fs-rpc: futures are boxed and local.

mod asked;
mod at_edge;
mod budget;
mod command;
mod condition;
mod condition_args;
mod condition_ask;
mod condition_leaves;
mod condition_makers;
mod condition_spec;
mod disclosure;
mod dispatch;
mod format;
mod format_checked;
mod format_reading;
#[cfg(feature = "conformance")]
mod format_rules;
mod fulfils;
mod handler;
mod judged;
mod link_plan;
mod offers;
#[cfg(feature = "fake")]
mod offers_fake;
#[cfg(feature = "conformance")]
mod offers_rules;
mod offers_source;
mod os;
mod os_presence;
#[cfg(feature = "conformance")]
mod os_state_rules;
mod parent;
mod permit;
mod profile;
mod proof;
#[cfg(feature = "conformance")]
mod proof_kit;
mod proof_secret;
mod registry;
pub mod renderer_contract;
mod trail;
mod tree;

pub use self::asked::{Asked, Cleared};
pub use self::at_edge::AtEdge;
pub use self::budget::{AI_TASKS, Budget, DEPTH, SECONDS, STEPS, Used};
pub use self::command::{Command, Stamped};
pub use self::condition::{All, Answering, Any, Condition, Not, One};
pub use self::condition_args::{SPEC_ARGS_MAX, SPEC_DEPTH_MAX, SPEC_NODES_MAX, SPEC_TEXT_MAX};
pub use self::condition_ask::ConditionAsk;
pub use self::condition_leaves::{
    FACT_ANCHOR, FACT_SENDER_KIND, RECORD_LEAVES, anchor_ref_fact, field_fact,
    register_record_leaves,
};
pub use self::condition_makers::{COMBINATORS, register_combinators};
pub use self::condition_spec::{
    ABOUT, ABOUT_KIND, ABOUT_RECORD, Bound, ConditionMaker, ConditionSpec, Makers,
};
pub use self::disclosure::Disclosure;
pub use self::dispatch::{Dispatch, Link, Reply, Router};
pub use self::format::{
    BoundedWriter, Format, FormatProblem, MeasuredFacts, Written, convert_checked,
};
pub use self::format_checked::{CheckedReading, ImportStep};
pub use self::format_reading::{LeftOut, Made, NEVER_IMPORTED, ReadLimits, Reading, ReadingBreach};
#[cfg(feature = "conformance")]
pub use self::format_rules::run_format;
pub use self::fulfils::Fulfils;
pub use self::handler::{Handler, Handlers};
pub use self::judged::{Fulfilled, Judged, Unfulfilled};
pub use self::link_plan::{
    EVERY_PART, LINK_KEY, LINKED, LinkPlan, PLAN_PARTS_MAX, PLAN_TEXT_MAX, PLAN_WAYS_MAX, PROCESS,
    Way,
};
pub use self::offers::{Locked, Offer, Offers, Resolved};
#[cfg(feature = "fake")]
pub use self::offers_fake::FakeOffers;
#[cfg(feature = "conformance")]
pub use self::offers_rules::{check_offers, check_offers_hidden, check_offers_value};
pub use self::offers_source::{OffersScope, OffersSource};
pub use self::os::{
    ARG_DIGEST, ARG_SOURCE, ARG_TRANSACTION, ARG_VERSION, Host, OsBackend, PACKAGE_RESTORE,
};
pub use self::os_presence::{PACKAGE_STATE, Presence, SystemVersion};
#[cfg(feature = "conformance")]
pub use self::os_state_rules::{StateCase, check_package_state, check_state_unaskable};
pub use self::parent::{Object, ObjectRef};
pub use self::permit::Permit;
pub use self::profile::{
    PROFILE_NAME_MAX, Permits, ProfileRef, ProfileSubject, SEAT_PROFILE_PREFIX,
    refuse_profile_write,
};
pub use self::proof::{
    NOT_SHOWN, PROOF_MAX, PROOFS_MAX, PROVABLE, ProofAsk, Redeem, Sight, not_shown,
};
#[cfg(feature = "conformance")]
pub use self::proof_kit::{
    LinkMode, NO_SOCKET, OLD, PROOF_ROWS, Pending, ProofFailure, ProofFixture, ProofReport,
    ProofScene, ProofSeat, ProofSkip, ProofWorld, SocketSide, SocketWorlds, WrittenDown,
    run_proofs,
};
pub use self::proof_secret::{Proof, Proven};
pub use self::registry::{Keyed, Refused, Registry};
pub use self::trail::{Frame, Trail};
pub use self::tree::{Node, Renderer, TreeAsk};
/// The three answers of a [`Condition`]; the type and its logic live in the decision standard ([`crate::decision`]).
pub use fs_kernel_decision::Answer;
/// The checked names the object model speaks in. They live in `fs_kernel_types::contract_name`, where every contract crate can reach them.
pub use fs_kernel_types::contract_name::{
    COMMAND_KEY_MAX, CheckedName, CommandKey, KIND_KEY_MAX, KIND_NAME_MAX, KindKey, KindName,
};
#[cfg(feature = "conformance")]
pub use fs_kernel_types::contract_name::{NameFault, check_name};
