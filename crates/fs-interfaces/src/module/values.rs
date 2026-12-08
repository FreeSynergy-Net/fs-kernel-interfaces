//! Plain values of the module contract (mirror `schema/formsource.capnp`; the receiving end converts the wire).
//!
//! Pattern: Value Object - data without behaviour, equal values are equal. Deviation: the structs are `#[non_exhaustive]` (fields
//! may be appended later), so code outside this crate builds them with `Default` plus assignment or a constructor, not a literal.

use super::{ChangeRef, Conflict};
use crate::object::ConditionSpec;

/// Pattern: Idempotent Receiver - the same non-empty key acts once; both empty = no run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct StepRef {
    /// The run (opaque text).
    pub run: String,
    /// The step in the run.
    pub step: String,
}

impl StepRef {
    /// The step `step` of the run `run`.
    #[must_use]
    pub fn new(run: &str, step: &str) -> Self {
        Self {
            run: run.into(),
            step: step.into(),
        }
    }
}

/// One field: dotted field name of the module and the value as text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Value {
    /// The field name.
    pub path: String,
    /// The value as text.
    pub text: String,
    /// All languages of a name the system gave (`textMap` on the wire, the AS2 `nameMap`); empty = `text` is as written (a
    /// person's own words). With entries, `text` stays filled with the untagged or English value, which an old reader shows.
    /// Only a service fills it, in answers: in the arguments of an [`Invocation`] it is empty (the door refuses it,
    /// `bad-arguments`), so [`Invocation::canonical`] does not read it.
    pub text_map: fs_types::Line,
}

impl Value {
    /// The field `path` with the value `text`.
    #[must_use]
    pub fn new(path: &str, text: &str) -> Self {
        Self {
            path: path.into(),
            text: text.into(),
            text_map: fs_types::Line::default(),
        }
    }
}

/// A hidden field and why.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct HiddenField {
    /// The field name.
    pub path: String,
    /// Why.
    pub reason: super::HiddenReason,
}

impl HiddenField {
    /// The field `path`, hidden for `reason`.
    #[must_use]
    pub fn new(path: &str, reason: super::HiddenReason) -> Self {
        Self {
            path: path.into(),
            reason,
        }
    }
}

/// One record as shown to the asking person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RecordView {
    /// The record id.
    pub id: String,
    /// Commands the person may run on it. The module LISTS what it offers on this record and checks no rights; the
    /// wrapper only strikes: what the rules deny and what the [`Declaration`](super::Declaration) does not declare.
    /// The wrapper never adds a key.
    pub may: Vec<String>,
    /// Hidden fields.
    pub hidden: Vec<HiddenField>,
    /// The values.
    pub values: Vec<Value>,
}

/// What `page` asks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct PageQuery {
    /// The form key `name@x.y.z`.
    pub form: String,
    /// The scope.
    pub scope: String,
    /// The cursor of the last page; empty at the start.
    pub cursor: String,
    /// At most this many; 0 = the default of the service.
    pub limit: u32,
    /// The `where` of the wire (level 3); `None` = every record. A module is never handed one: the wrapper applies it (`ModuleRead::filters`).
    pub filter: Option<ConditionSpec>,
    /// The type of the source that asks (`type` of its entry in `catalog/forms.json`); `None` = not named (the wire field
    /// is empty) and the form key alone decides, as before. Which entry answers: [`PageQuery::pick`].
    pub source_type: Option<super::TargetType>,
}

impl PageQuery {
    /// The same query, only the records `spec` answers `Yes` for.
    #[must_use]
    pub fn only(mut self, spec: ConditionSpec) -> Self {
        self.filter = Some(spec);
        self
    }
}

/// One page of records.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Page {
    /// The records.
    pub records: Vec<RecordView>,
    /// The exact total, if known.
    pub total: Option<u64>,
    /// An estimated total, if no exact one.
    pub estimate: Option<u64>,
    /// Commands the person may run on the set; filled like [`RecordView::may`].
    pub may: Vec<String>,
    /// The cursor of the next page; empty = last page.
    pub next: String,
    /// The echo for the wire field `type`: the type of the entry that answered ([`super::AnsweredType::of`] after
    /// [`PageQuery::pick`]). A module that does not read `type` leaves it as it is (nothing).
    pub answered: super::AnsweredType,
}

/// The bytes of a binary field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Blob {
    /// The media type.
    pub media_type: String,
    /// The bytes.
    pub bytes: Vec<u8>,
}

/// Pattern: Command - one change asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Invocation {
    /// The key of the contract (`card.move`).
    pub command: String,
    /// The record it is about, if any.
    pub record: Option<String>,
    /// Arguments, by field name of the module.
    pub args: Vec<Value>,
    /// The revision the caller saw (compare-and-set); `None` = no check.
    pub expect: Option<String>,
    /// Idempotency key; `None` = no run.
    pub step: Option<StepRef>,
}

impl Invocation {
    /// Pattern: Request Fingerprint (IETF draft-ietf-httpapi-idempotency-key-header 2.7, Stripe) - the bytes of WHAT was asked, so a
    /// store can tell a real repeat of a `step` from another request under the same key. Each part is length-prefixed (u64 LE, so
    /// `("ab","c")` and `("a","bc")` differ): `command`, `record` (a presence byte, then the text), the arguments sorted by
    /// `(path, text)` (count first, then path and text of each), `expect` (presence byte, then the text). `step` is NOT part of it.
    /// Deviation: no hash here, the caller hashes the bytes (the hash belongs to the store).
    #[must_use]
    pub fn canonical(&self) -> Vec<u8> {
        fn put(out: &mut Vec<u8>, text: &str) {
            out.extend_from_slice(&(text.len() as u64).to_le_bytes());
            out.extend_from_slice(text.as_bytes());
        }
        fn put_opt(out: &mut Vec<u8>, text: Option<&str>) {
            match text {
                Some(t) => {
                    out.push(1);
                    put(out, t);
                }
                None => out.push(0),
            }
        }
        let mut out = Vec::new();
        put(&mut out, &self.command);
        put_opt(&mut out, self.record.as_deref());
        let mut args: Vec<&Value> = self.args.iter().collect();
        args.sort_by(|a, b| (&a.path, &a.text).cmp(&(&b.path, &b.text)));
        out.extend_from_slice(&(args.len() as u64).to_le_bytes());
        for v in args {
            put(&mut out, &v.path);
            put(&mut out, &v.text);
        }
        put_opt(&mut out, self.expect.as_deref());
        out
    }
}

/// What a write made or changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Applied {
    /// The record it points at; empty = none.
    pub record: String,
    /// A short code for people.
    pub text: String,
    /// The change made, if one was recorded.
    pub change: Option<ChangeRef>,
}

/// Pattern: Result Object - a refusal as a value: `form-source-<kind>` with a status, never a foreign sentence.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Refusal {
    /// The kind (`forbidden`, `conflict`, ...).
    pub kind: String,
    /// The HTTP-like status (403, 409, ...).
    pub status: u16,
    /// A code or short text for people.
    pub detail: String,
    /// At `conflict`: the details.
    pub conflict: Option<Conflict>,
}

impl Refusal {
    /// `form-source-<kind>` with a status and a code or short text; no conflict. Public so other contracts
    /// (`fs-kernel-scene-stage`) build their refusals on it instead of filling the fields by hand.
    #[must_use]
    pub fn of(kind: &str, status: u16, detail: &str) -> Self {
        Self {
            kind: kind.into(),
            status,
            detail: detail.into(),
            conflict: None,
        }
    }

    /// `form-source-conflict` 409 with the typed conflict.
    #[must_use]
    pub fn conflict(detail: &str, conflict: Conflict) -> Self {
        Self {
            conflict: Some(conflict),
            ..Self::of("conflict", 409, detail)
        }
    }

    /// `form-source-unknown-scope` 404: the module does not know the scope (see
    /// [`ModuleRead::resolve_scope`](super::ModuleRead::resolve_scope)).
    #[must_use]
    pub fn unknown_scope(detail: &str) -> Self {
        Self::of("unknown-scope", 404, detail)
    }

    /// `form-source-step-reused` 422: the `step` key was already used for another request (or by another sender); nothing was
    /// written. Pattern: Idempotent Receiver with request fingerprint; 422 because the payload differs (409 is for "still running").
    #[must_use]
    pub fn step_reused(detail: &str) -> Self {
        Self::of("step-reused", 422, detail)
    }

    /// `form-source-forbidden` 403 for a rules `Deny`.
    #[must_use]
    pub fn forbidden(reason: &str) -> Self {
        Self::of("forbidden", 403, reason)
    }

    /// The refusal as it may LEAVE the door: one with an empty kind or a status outside 400-599 (a
    /// `Refusal::default()`, a half-filled one) says nothing a caller may rely on, so it leaves as `internal` 500, with
    /// nothing of what it carried. Every other refusal is unchanged.
    #[must_use]
    pub fn or_internal(self) -> Self {
        if self.kind.trim().is_empty() || !(400..=599).contains(&self.status) {
            return Self::of("internal", 500, "");
        }
        self
    }
}
