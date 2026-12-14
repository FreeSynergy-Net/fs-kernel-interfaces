//! The filtering source of `tests/filter.rs`, strict or broken in one way.
//!
//! Pattern: Fake Object (five records; one field of one and the whole of another are hidden from the second asker).
#![allow(clippy::unused_async_trait_impl)] // the generated server trait is async

use std::rc::Rc;

use fs_kernel_interfaces::common_capnp::condition_spec;
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::module::Value;
use fs_kernel_interfaces::object::{ABOUT_KIND, ABOUT_RECORD, Answer, Bound, ConditionSpec};

pub const FORM: &str = "single-record@1.2.0";
pub const PLAIN: &str = "cards-in-columns@1.0.0";
/// (id, title, secret). The second asker is not given the secret of `r1` and does not see `r3` at all.
const STORE: [(&str, &str, &str); 5] = [
    ("r1", "t", "s"),
    ("r2", "u", "q"),
    ("r3", "u", "q"),
    ("r4", "u", "q"),
    ("r5", "z", "q"),
];
/// The most records one call examines, and so also the largest page.
const BOUND: usize = 2;

#[derive(Clone, Copy, PartialEq)]
pub enum Broken {
    Nothing,
    ReadsTheStore,
    CountsTheStore,
    IgnoresUnknown,
    Unfiltered,
    BorrowsRights,
    IgnoresWhere,
    OpenIsYesInAll,
    OtherOrder,
    CountsInvisible,
    CutsDeep,
    StopsAtBound,
}

pub struct Source {
    pub owner: bool,
    pub broken: Broken,
}

/// A leaf of this fake: "field = value", `*` = any value.
pub fn is(field: &str, value: &str) -> ConditionSpec {
    let mut spec = ConditionSpec::default();
    spec.kind = "is".into();
    spec.args = vec![Value::new("field", field), Value::new("value", value)];
    spec
}

fn spec_of(r: condition_spec::Reader<'_>, depth: u32, cuts: bool) -> capnp::Result<ConditionSpec> {
    if depth > 4 {
        return if cuts {
            Ok(is("title", "*"))
        } else {
            Err(bad())
        };
    }
    let mut spec = ConditionSpec::default();
    spec.kind = r.get_kind()?.to_string()?;
    for a in r.get_args()? {
        spec.args
            .push(Value::new(a.get_path()?.to_str()?, a.get_text()?.to_str()?));
    }
    for p in r.get_parts()? {
        spec.parts.push(spec_of(p, depth + 1, cuts)?);
    }
    Ok(spec)
}

fn bad() -> capnp::Error {
    capnp::Error::failed("form-source-bad-arguments: not a filter of this form".into())
}

impl Source {
    /// Every part is read (never short-cut), so an unknown part always fails the call.
    fn ask(&self, spec: &Bound, fields: &[(&str, &str)]) -> capnp::Result<Answer> {
        let parts = spec
            .parts()
            .iter()
            .map(|p| self.ask(p, fields))
            .collect::<capnp::Result<Vec<_>>>()?;
        match spec.kind() {
            "not" if parts.len() == 1 => Ok(parts[0].not()),
            "any" if !parts.is_empty() => Ok(parts.into_iter().fold(Answer::No, Answer::or)),
            "all" if !parts.is_empty() => Ok(parts
                .into_iter()
                .filter(|a| self.broken != Broken::OpenIsYesInAll || *a != Answer::Open)
                .fold(Answer::Yes, Answer::and)),
            "is" if parts.is_empty() => {
                let (mut field, mut value) = (None, None);
                for a in spec.args() {
                    let slot = match a.path.as_str() {
                        "field" => &mut field,
                        "value" => &mut value,
                        _ => return Err(bad()),
                    };
                    if slot.replace(a.text.as_str()).is_some() {
                        return Err(bad());
                    }
                }
                let (Some(field), Some(value)) = (field, value) else {
                    return Err(bad());
                };
                Ok(match fields.iter().find(|(p, _)| *p == field) {
                    Some((_, v)) if *v == value || value == "*" => Answer::Yes,
                    Some(_) => Answer::No,
                    None => Answer::Open,
                })
            }
            "member" if self.broken == Broken::BorrowsRights => Ok(Answer::Yes),
            _ if self.broken == Broken::IgnoresUnknown => Ok(Answer::Open),
            _ => Err(bad()),
        }
    }
}

impl form_source::Server for Source {
    async fn page(
        self: Rc<Self>,
        p: form_source::PageParams,
        mut r: form_source::PageResults,
    ) -> Result<(), capnp::Error> {
        let p = p.get()?;
        let form = p.get_form()?.to_str()?;
        let spec = if p.has_where() && self.broken != Broken::IgnoresWhere {
            Some(spec_of(p.get_where()?, 0, self.broken == Broken::CutsDeep)?)
        } else {
            None
        };
        if spec.is_some() && form != FORM && self.broken != Broken::Unfiltered {
            return Err(capnp::Error::failed(
                "form-source-unsupported: cannot filter".into(),
            ));
        }
        let spec = spec.filter(|_| form == FORM);
        let sees = |id: &str| self.owner || id != "r3";
        // The records this call walks over: those the asker sees. The cursor is a place in this list.
        let all_count = spec.is_some() && self.broken == Broken::CountsInvisible;
        let mut walk: Vec<_> = STORE
            .into_iter()
            .filter(|(id, ..)| all_count || sees(id))
            .collect();
        if spec.is_some() && self.broken == Broken::OtherOrder {
            walk.reverse();
        }
        let skip: usize = std::str::from_utf8(p.get_cursor()?.get_opaque()?)
            .ok()
            .and_then(|t| t.parse().ok())
            .unwrap_or(0);
        let limit = match p.get_limit() {
            0 => BOUND,
            n => (n as usize).min(BOUND),
        };
        let (mut shown, mut in_store, mut end) = (Vec::new(), 0u64, skip);
        let mut examined = 0;
        for (id, title, secret) in walk.iter().copied().skip(skip) {
            if shown.len() == limit || examined == BOUND {
                break;
            }
            (examined, end) = (examined + 1, end + 1);
            let full = [("title", title), ("secret", secret)];
            // The cut record: the second asker is not given the secret of r1.
            let cut = if !self.owner && id == "r1" { 1 } else { 2 };
            if let Some(spec) = &spec {
                let facts = [Value::new(ABOUT_RECORD, id), Value::new(ABOUT_KIND, "Note")];
                let asked = spec.about(&facts).map_err(|_| bad())?;
                let read = if self.broken == Broken::ReadsTheStore {
                    &full[..]
                } else {
                    &full[..cut]
                };
                if self.ask(&asked, read)? != Answer::Yes || !sees(id) {
                    continue;
                }
            }
            shown.push((id, full, cut));
        }
        if let Some(spec) = &spec {
            for (_, title, secret) in STORE {
                let full = [("title", title), ("secret", secret)];
                let asked = spec.about(&[]).map_err(|_| bad())?;
                in_store += u64::from(self.ask(&asked, &full)? == Answer::Yes);
            }
        }
        let mut out = r.get();
        let mut view = out.reborrow().init_page();
        // Under a `where` the total is not known: the call does not examine everything.
        if spec.is_none() {
            view.set_has_total(true);
            view.set_total(walk.len() as u64);
        } else if self.broken == Broken::CountsTheStore {
            view.set_has_total(true);
            view.set_total(in_store);
        }
        let mut list = view.init_records(u32::try_from(shown.len()).unwrap_or(0));
        for (i, (id, full, cut)) in (0u32..).zip(&shown) {
            let mut rec = list.reborrow().get(i);
            rec.set_id(*id);
            let mut values = rec.init_values(u32::try_from(*cut).unwrap_or(0));
            for (j, (path, text)) in (0u32..).zip(&full[..*cut]) {
                let mut v = values.reborrow().get(j);
                v.set_path(*path);
                v.set_text(*text);
            }
        }
        let stops = self.broken == Broken::StopsAtBound && spec.is_some() && examined == BOUND;
        if end < walk.len() && !stops {
            out.init_next().set_opaque(end.to_string().as_bytes());
        }
        Ok(())
    }
}
