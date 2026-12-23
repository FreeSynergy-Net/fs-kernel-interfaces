//! `sees_limits` of a catalog: the bounds of one `sees` decision, as the object host reads them.
//!
//! Pattern: Value Object (parse once at the edge; the host clamps both under the floor of its code, a catalog can lower them, never lift the floor).

use super::parse::{Obj, put};
use super::problem::CatalogProblem;
use super::words::LimitCount;
use serde_json::{Map, Value};

/// The bounds of a `sees` decision; a missing one is the host's default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SeesLimits {
    /// The most hops through `via`/`through` sources.
    pub hops: Option<LimitCount>,
    /// The most records one decision scans.
    pub scan: Option<LimitCount>,
}

impl SeesLimits {
    pub(crate) fn read(value: &Value, path: &str) -> Result<Self, CatalogProblem> {
        let mut o = Obj::of(value, path)?;
        let limits = Self {
            hops: o.count("hops")?,
            scan: o.count("scan")?,
        };
        o.finish()?;
        Ok(limits)
    }

    pub(crate) fn to_value(self) -> Value {
        let mut m = Map::new();
        for (key, n) in [("hops", self.hops), ("scan", self.scan)] {
            if let Some(n) = n {
                put(&mut m, key, n.get());
            }
        }
        Value::Object(m)
    }
}
