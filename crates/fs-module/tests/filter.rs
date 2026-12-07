//! The rows W1-W8 and W10 (`where` on `page`) against a small filtering source, and the counter-proofs: a source that breaks
//! a rule turns exactly that row red.
//!
//! Pattern: Fake Object (two records, one field of one record hidden from the second asker).
#![allow(clippy::unused_async_trait_impl)] // the generated server trait is async

use std::rc::Rc;

use fs_interfaces::common_capnp::condition_spec;
use fs_interfaces::formsource_capnp::form_source;
use fs_interfaces::module::Value;
use fs_interfaces::object::{ABOUT_KIND, ABOUT_RECORD, Answer, ConditionSpec};
use fs_module::conformance::{Report, run_conformance};
use fs_module::{DeclaredCommand, DeclaredForm, FilterCase, FormSourceFixture, Sample};
use tokio::task::LocalSet;

const FORM: &str = "single-record@1.2.0";
const PLAIN: &str = "cards-in-columns@1.0.0";
/// (id, title, secret)
const STORE: [(&str, &str, &str); 2] = [("r1", "t", "s"), ("r2", "u", "q")];

#[derive(Clone, Copy, PartialEq)]
enum Broken {
    Nothing,
    ReadsTheStore,
    CountsTheStore,
    IgnoresUnknown,
    Unfiltered,
    BorrowsRights,
}

struct Source {
    owner: bool,
    broken: Broken,
}

fn spec_of(r: condition_spec::Reader<'_>, depth: u32) -> capnp::Result<ConditionSpec> {
    if depth > 4 {
        return Err(bad());
    }
    let mut spec = ConditionSpec::default();
    spec.kind = r.get_kind()?.to_string()?;
    for a in r.get_args()? {
        spec.args
            .push(Value::new(a.get_path()?.to_str()?, a.get_text()?.to_str()?));
    }
    for p in r.get_parts()? {
        spec.parts.push(spec_of(p, depth + 1)?);
    }
    Ok(spec)
}

fn bad() -> capnp::Error {
    capnp::Error::failed("form-source-bad-arguments: not a filter of this form".into())
}

impl Source {
    /// Every part is read (never short-cut), so an unknown part always fails the call.
    fn ask(&self, spec: &ConditionSpec, fields: &[(&str, &str)]) -> capnp::Result<Answer> {
        let parts = spec
            .parts
            .iter()
            .map(|p| self.ask(p, fields))
            .collect::<capnp::Result<Vec<_>>>()?;
        match spec.kind.as_str() {
            "not" if parts.len() == 1 => Ok(parts[0].not()),
            "any" if !parts.is_empty() => Ok(parts.into_iter().fold(Answer::No, Answer::or)),
            "all" if !parts.is_empty() => Ok(parts.into_iter().fold(Answer::Yes, Answer::and)),
            "is" if parts.is_empty() => {
                let (mut field, mut value) = (None, None);
                for a in &spec.args {
                    let slot = match a.path.as_str() {
                        "field" => &mut field,
                        "value" => &mut value,
                        ABOUT_RECORD | ABOUT_KIND => continue,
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
        let spec = if p.has_where() {
            Some(spec_of(p.get_where()?, 0)?)
        } else {
            None
        };
        if spec.is_some() && form != FORM && self.broken != Broken::Unfiltered {
            return Err(capnp::Error::failed(
                "form-source-unsupported: cannot filter".into(),
            ));
        }
        let (mut shown, mut in_store) = (Vec::new(), 0u64);
        for (id, title, secret) in STORE {
            let full = [("title", title), ("secret", secret)];
            // The cut record: the second asker is not given the secret of r1.
            let cut = if !self.owner && id == "r1" { 1 } else { 2 };
            if let Some(spec) = spec.as_ref().filter(|_| form == FORM) {
                let facts = [Value::new(ABOUT_RECORD, id), Value::new(ABOUT_KIND, "Note")];
                let asked = spec.about(&facts).map_err(|_| bad())?;
                in_store += u64::from(self.ask(&asked, &full)? == Answer::Yes);
                let read = if self.broken == Broken::ReadsTheStore {
                    &full[..]
                } else {
                    &full[..cut]
                };
                if self.ask(&asked, read)? != Answer::Yes {
                    continue;
                }
            } else {
                in_store += 1;
            }
            shown.push((id, full, cut));
        }
        let skip: usize = std::str::from_utf8(p.get_cursor()?.get_opaque()?)
            .ok()
            .and_then(|t| t.parse().ok())
            .unwrap_or(0);
        let limit = match p.get_limit() {
            0 => 100,
            n => n as usize,
        };
        let end = skip.saturating_add(limit).min(shown.len());
        let slice = shown.get(skip..end).unwrap_or_default();
        let mut out = r.get();
        let mut view = out.reborrow().init_page();
        view.set_has_total(true);
        view.set_total(if self.broken == Broken::CountsTheStore {
            in_store
        } else {
            shown.len() as u64
        });
        let mut list = view.init_records(u32::try_from(slice.len()).unwrap_or(0));
        for (i, (id, full, cut)) in (0u32..).zip(slice) {
            let mut rec = list.reborrow().get(i);
            rec.set_id(*id);
            let mut values = rec.init_values(u32::try_from(*cut).unwrap_or(0));
            for (j, (path, text)) in (0u32..).zip(&full[..*cut]) {
                let mut v = values.reborrow().get(j);
                v.set_path(*path);
                v.set_text(*text);
            }
        }
        if end < shown.len() {
            out.init_next().set_opaque(end.to_string().as_bytes());
        }
        Ok(())
    }
}

fn client(owner: bool, broken: Broken) -> form_source::Client {
    capnp_rpc::new_client(Source { owner, broken })
}

fn is(field: &str, value: &str) -> ConditionSpec {
    let mut spec = ConditionSpec::default();
    spec.kind = "is".into();
    spec.args = vec![Value::new("field", field), Value::new("value", value)];
    spec
}

struct Fixture(Broken);

impl FormSourceFixture for Fixture {
    fn client(&self) -> form_source::Client {
        client(true, self.0)
    }
    fn forms(&self) -> Vec<DeclaredForm> {
        Vec::new()
    }
    fn commands(&self) -> Vec<DeclaredCommand> {
        Vec::new()
    }
    fn samples(&self) -> Vec<Sample> {
        Vec::new()
    }
    fn filter(&self) -> Option<FilterCase> {
        let mut c = FilterCase::new(FORM, client(false, self.0), "r1");
        c.secret_is = is("secret", "s");
        c.secret_not = is("secret", "x");
        c.visible_is = is("title", "t");
        c.always = is("title", "*");
        let mut deep = is("title", "t");
        for _ in 0..6 {
            let mut outer = ConditionSpec::default();
            outer.kind = "not".into();
            outer.parts = vec![deep];
            deep = outer;
        }
        c.beyond = vec![deep];
        c.borrowed.kind = "member".into();
        c.unfilterable = Some((PLAIN.into(), String::new()));
        Some(c)
    }
}

/// The failed filter rows. The other rules are not the subject here (this source serves `page` only).
async fn red(broken: Broken) -> Vec<String> {
    let r: Report = LocalSet::new()
        .run_until(async { run_conformance(&Fixture(broken)).await })
        .await;
    assert!(
        !r.skipped.iter().any(|s| s.starts_with('W')),
        "{:#?}",
        r.skipped
    );
    r.failures
        .into_iter()
        .filter(|f| f.starts_with('W'))
        .collect()
}

#[tokio::test(flavor = "current_thread")]
async fn a_strict_source_passes_the_filter_rows() {
    let failed = red(Broken::Nothing).await;
    assert!(failed.is_empty(), "{failed:#?}");
}

#[tokio::test(flavor = "current_thread")]
async fn each_broken_source_turns_its_row_red() {
    for (broken, rows) in [
        (Broken::ReadsTheStore, &["W1 ", "W2 "][..]),
        (Broken::CountsTheStore, &["W1 ", "W4 "][..]),
        (Broken::IgnoresUnknown, &["W5 "][..]),
        (Broken::Unfiltered, &["W6 "][..]),
        (Broken::BorrowsRights, &["W10 "][..]),
    ] {
        let failed = red(broken).await;
        for row in rows {
            assert!(
                failed.iter().any(|f| f.starts_with(row)),
                "{row}: {failed:#?}"
            );
        }
    }
}
