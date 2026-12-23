//! The small top-level rows of a catalog: `requires`, `parents`, `owner`, `projections`.
//!
//! Pattern: Value Object (parse once at the edge).

use super::parse::{Obj, put, put_text};
use super::problem::CatalogProblem;
use crate::sheet::{ModuleName, ModuleNeed, ParentPin, plain_version};
use fs_kernel_signing::Digest;
use serde_json::{Map, Value};

/// The word of the service shell: it may run without an owner only on the exact `optional`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OwnerNeed {
    /// The service may run without an owner.
    Optional,
    /// The service needs an owner.
    Required,
}

impl OwnerNeed {
    pub(crate) fn from_word(word: &str) -> Option<Self> {
        match word {
            "optional" => Some(Self::Optional),
            "required" => Some(Self::Required),
            _ => None,
        }
    }

    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Optional => "optional",
            Self::Required => "required",
        }
    }
}

/// The named shapes a native word may read: a JSON object, checked against the kinds by the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projections(Map<String, Value>);

impl Projections {
    pub(crate) fn read(value: &Value) -> Option<Self> {
        value.as_object().map(|m| Self(m.clone()))
    }

    /// The projections as the JSON the host reads.
    #[must_use]
    pub fn as_json(&self) -> Value {
        Value::Object(self.0.clone())
    }
}

pub(crate) fn read_need(value: &Value, path: &str) -> Result<ModuleNeed, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let module = o.need_word("module", |t| ModuleName::parse(t).ok())?;
    let required = o
        .need("required")?
        .as_bool()
        .ok_or_else(|| o.wrong("required"))?;
    let at_least = o.word("at_least", plain_version)?;
    o.finish()?;
    Ok(ModuleNeed {
        module,
        required,
        at_least,
    })
}

pub(crate) fn need_value(n: &ModuleNeed) -> Value {
    let mut m = Map::new();
    put(&mut m, "module", n.module.as_str());
    put(&mut m, "required", n.required);
    put_text(
        &mut m,
        "at_least",
        n.at_least.as_ref().map(ToString::to_string).as_deref(),
    );
    Value::Object(m)
}

pub(crate) fn read_parent(value: &Value, path: &str) -> Result<ParentPin, CatalogProblem> {
    let mut o = Obj::of(value, path)?;
    let module = o.need_word("module", |t| ModuleName::parse(t).ok())?;
    let version = o.need_word("version", plain_version)?;
    let digest = o.need_word("digest", |t| {
        let hex = t
            .strip_prefix("sha256-")
            .or_else(|| t.strip_prefix("sha256:"))
            .unwrap_or(t);
        (!hex.bytes().any(|b| b.is_ascii_uppercase())).then(|| Digest::parse(hex).ok())?
    })?;
    o.finish()?;
    Ok(ParentPin {
        module,
        version,
        digest,
    })
}

pub(crate) fn parent_value(p: &ParentPin) -> Value {
    serde_json::json!({ "module": p.module.as_str(), "version": p.version.to_string(), "digest": p.digest.as_str() })
}
