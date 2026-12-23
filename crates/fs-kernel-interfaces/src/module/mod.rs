//! The module side of rights (`FormSource` level 2): `Context`, `RightsRules`, `ModuleRead`, `ModuleCore` and their values.
//!
//! Pattern: Template Method (as a wrapper) + Strategy - a module delivers only reading, changing, taking back and its own
//! rules and its declaration ([`ModuleRead`], [`ModuleCore`], [`RightsRules`], [`Declaration`]); the order declared -> check ->
//! stamp -> change -> record -> report is written ONCE, in the
//! wrapper `fs_rpc::Guarded<M>` (not here: this crate stays free of tokio and fs-rpc). Deviation: no default flow in the
//! trait (in Rust it could be overridden and the check skipped), a generic wrapper instead.
//!
//! Deviation from trait-delta rule 6 ("`#[non_exhaustive]` only on enums"): the structs `Context`, `Claimed`, `Ask` and the
//! value structs of `values` are `#[non_exhaustive]` too. Reason: the contract only grows (append only), and a struct literal
//! outside this crate (above all of `Context`) must not be possible; rule 6 would allow new fields only as a breaking change.
//! (`RightsRules::hidden` has no default method, as rule 6 asks.)
//!
//! The contracts only grow (append only): the types that may get new variants are `#[non_exhaustive]`; the value types
//! of [`values`] are plain data that the wrapper and the modules build. The Cap'n Proto conversion is not part of this module: the
//! receiving end (`fs_rpc`) turns the wire into these values, which mirror `schema/formsource.capnp`.

mod allowed;
mod audience;
mod blob_decl;
mod caller;
mod candidate;
mod change;
mod claimed;
mod context;
mod core;
mod declaration;
mod denied;
mod field_desc;
mod filter;
mod follow;
mod form_entry;
mod form_word;
mod initiator;
pub mod kinds;
mod module_seat;
mod named;
mod named_kind;
mod notice;
mod origin;
mod page_audience;
mod program;
mod provider_kind;
mod pulled;
mod refusal;
mod revert;
mod revision_token;
mod rules;
mod run_mark;
mod sees;
mod served;
mod source_level;
mod target;
mod values;
mod words;

#[cfg(feature = "fake")]
pub mod fake;

pub use self::allowed::Allowed;
pub use self::audience::{
    AI_NOT_ALLOWED_CODE, Admitted, AiAccess, Audience, AudienceFlags, HasAudience, NotForThisActor,
    SeatOnly,
};
pub use self::blob_decl::{BlobDecl, DoorBlobLimits};
pub use self::caller::Caller;
pub use self::candidate::{AbsentReason, Candidate, CandidatePage, Rest};
pub use self::change::{ChangeKind, ChangePage, ChangeRef, ChangesQuery, Conflict, FieldClash};
pub use self::claimed::Claimed;
pub use self::context::{Actor, Connection, ConnectionMark, Context};
pub use self::core::{ChangeFeed, FeedBreak, FeedLoss, ModuleCore, ModuleRead};
pub use self::declaration::{CommandFacts, Declaration, KEY_SHOWN_MAX, READ_SET};
pub use self::denied::Denied;
pub use self::field_desc::{FieldDesc, RawField};
pub use self::follow::Follow;
pub use self::form_entry::{FormEntry, FormEntryProblem, FormMap, RawFormEntry, RawFormMap};
pub use self::form_word::{FORM_WORD_MAX, FieldBasic, FormWord};
pub use self::initiator::Initiator;
pub use self::module_seat::ModuleSeat;
pub use self::named::Named;
pub use self::named_kind::NamedKind;
pub use self::notice::Notice;
pub use self::origin::Origin;
pub use self::page_audience::PageAudiences;
pub use self::program::{PROGRAM_NAME_MAX, ProgramName};
pub use self::provider_kind::{ProviderKind, SAMPLE_PROVIDER};
pub use self::pulled::{PulledBlob, PulledSize};
pub use self::refusal::Refusal;
pub use self::revert::{ClearedRevert, admit_revert};
pub use self::revision_token::RevisionToken;
pub use self::rules::{Ask, HiddenReason, RightsRules, Seen, Verdict};
pub use self::run_mark::RunMark;
pub use self::sees::Sees;
pub use self::served::{AnsweredType, ServedKey};
pub use self::source_level::SourceLevel;
pub use self::target::{RecordId, TargetType};
pub use self::values::{
    Applied, Blob, HiddenField, Invocation, Page, PageQuery, RecordView, StepRef, Value,
};
pub use self::words::{READ_COMMAND, REVERT_COMMAND, START_COMMAND, WATCH_COMMAND};
/// Who provides: the name object of [`ModuleRead::provider_name`]. It lives in `fs_kernel_types::contract_name`.
pub use fs_kernel_types::contract_name::{PROVIDER_NAME_MAX, ProviderName};
