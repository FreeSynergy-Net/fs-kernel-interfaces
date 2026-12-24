//! A kind graph that knows the eleven standard value kinds, for the tests of a host and of the install check.
//!
//! Pattern: Fake Object (fixed names, fixed basic types; no checker code, only the graph question).

use crate::ValueKindGraph;
use fs_kernel_interfaces::object::KindName;
use fs_kernel_types::BasicType;

/// The eleven names of the paper of the value kind names and the basic type each one stores its values as.
///
/// `currency-code` and `decimal-number` have no basic word of their own: both travel as `Text` (the canonical decimal form is text, `number.rs` of
/// fs-kernel-types), so a field that says `of = "decimal-number"` is a `text` field. `quantity` is the `measure` (value and unit) and `geo-point`
/// the `place` (a `geo:` point).
const KNOWN: [(&str, BasicType); 11] = [
    ("email-address", BasicType::Email),
    ("phone-number", BasicType::Phone),
    ("date-time", BasicType::DateTime),
    ("time-zone", BasicType::TimeZone),
    ("language-tag", BasicType::Language),
    ("media-type", BasicType::MediaType),
    ("geo-point", BasicType::Place),
    ("gtin", BasicType::Gtin),
    ("quantity", BasicType::Measure),
    ("currency-code", BasicType::Text),
    ("decimal-number", BasicType::Text),
];

/// The fake graph: knows exactly the eleven standard value kinds.
#[derive(Clone, Copy, Debug, Default)]
pub struct FakeValueKindGraph;

impl ValueKindGraph for FakeValueKindGraph {
    fn basic_of(&self, kind: &KindName) -> Option<BasicType> {
        use fs_kernel_interfaces::object::CheckedName as _;
        KNOWN
            .iter()
            .find(|(name, _)| *name == kind.as_str())
            .map(|(_, basic)| *basic)
    }
}
