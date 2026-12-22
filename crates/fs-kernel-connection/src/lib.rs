//! The connection standard, first step: the address rule and the one capability `Fetch`.
//!
//! * [`AddressRule`] - which address a fetch may go to (moved from `fs-events`): https only for a source, no user, only the
//!   entry's [`HostList`], every resolved address public; the answer is a word ([`AddressRefusal`]), never the address.
//! * [`Fetch`] - the trait: `fetch(entry, params, ctl)` gives [`Fetched`] (bounded bytes, media type, `Expires`/`ETag`, the name
//!   of the attribution, where it was served from) or a [`FetchRefusal`].
//! * What crosses it: [`SourceRef`], [`SourceParams`] (typed members only: [`CellParam`], [`TileParam`], [`DateWindow`]),
//!   [`Ctl`] (now, caps, limiter hint), [`SourceSheet`] (hosts and limits as data).
//! * Feature `kit`: the conformance kit every implementation must run. Feature `fake`: a recorded fake, no network.
//!
//! The address is parsed ONCE (WHATWG, the `url` crate) and [`CheckedUrl`] carries the parsed `Url`: a client builds its request
//! from it and never re-reads text. A fetch never connects without a checked address: an empty resolution is refused under every rule.
//!
//! No sockets, no DNS, no clock in here: the resolver's answer and the time are passed in, so the crate compiles for WASM and WASI.
//!
//! Deliberately not here: the HTTP implementation, the egress layer, the limiter, accounts and abilities (later steps of the
//! contract `CONTRACT-connection`).
//!
//! Pattern: Strategy (`Fetch`) + Specification (`AddressRule`) with Value Objects for everything that crosses them. Deviation: none.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod address_refusal;
mod address_rule;
mod attribution_ref;
mod byte_cap;
mod byte_range;
mod cache_facts;
mod cell_param;
mod ctl;
mod date_window;
mod etag;
mod fetch;
mod fetch_refusal;
mod fetched;
mod global_address;
mod host_list;
mod host_list_problem;
mod lease_ref;
mod limiter_hint;
mod param_member;
mod request_header;
mod served;
mod source_params;
mod source_ref;
mod source_sheet;
mod tile_param;
mod time_cap;

#[cfg(feature = "fake")]
pub mod fake;
#[cfg(feature = "kit")]
pub mod kit;

pub use address_refusal::AddressRefusal;
pub use address_rule::{AddressRule, CheckedUrl};
pub use attribution_ref::AttributionRef;
pub use byte_cap::{BYTE_CAP_CEILING, ByteCap};
pub use byte_range::ByteRange;
pub use cache_facts::CacheFacts;
pub use cell_param::CellParam;
pub use ctl::Ctl;
pub use date_window::DateWindow;
pub use etag::{ETAG_MAX, Etag};
pub use fetch::Fetch;
pub use fetch_refusal::FetchRefusal;
pub use fetched::Fetched;
pub use global_address::is_global;
pub use host_list::HostList;
pub use host_list_problem::HostListProblem;
pub use lease_ref::LeaseRef;
pub use limiter_hint::LimiterHint;
pub use param_member::ParamMember;
pub use request_header::HeaderName;
pub use served::Served;
pub use source_params::SourceParams;
pub use source_ref::SourceRef;
pub use source_sheet::SourceSheet;
pub use tile_param::{TileParam, ZOOM_MAX};
pub use time_cap::{TIME_CAP_CEILING, TimeCap};
