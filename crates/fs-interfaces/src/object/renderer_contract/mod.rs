//! The contract of a renderer's vocabulary: which kinds, value paths and words it emits, written once as data.
//!
//! Pattern: Registry data + Value Objects (parse, don't validate) - one TOML file per [`Renderer`](super::Renderer) key in
//! `data/renderers/`, read into [`RendererContract`]; the typed names ([`GanttKind`], [`GanttPath`], [`GanttRelation`]) can only be
//! made from a word the contract declares. Deviation: none. A renderer lives in a module crate, the component that reads its tree in
//! a component crate and components never depend on a module, so the vocabulary sits here, beside the trait they both know.
//!
//! What is deliberately NOT here: the words a user sees (text objects of the view), the scheduling rules (planning's `plan_of`),
//! any drawing. Run [`run_renderer_contract`] (feature `conformance`) over a renderer to prove it emits only what is declared.
//!
//! Files (each <= 300 lines): `read.rs` (the contract), `rules.rs` (kind and value rules), `words.rs` (key, role, value word), `gantt.rs` (the typed names), `kit.rs` (the kit row).

mod gantt;
#[cfg(feature = "conformance")]
mod kit;
mod read;
mod rules;
mod words;

pub use self::gantt::{GANTT_SOURCE, GanttKind, GanttPath, GanttRelation, gantt};
#[cfg(feature = "conformance")]
pub use self::kit::run_renderer_contract;
pub use self::read::{ContractProblem, RendererContract, ValuePath};
pub use self::rules::{KindRule, ValueRule, ValueShape};
pub use self::words::{NodeRole, RendererKey, ValueWord, WordNotListed};
