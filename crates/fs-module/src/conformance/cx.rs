//! Report, context and the small client helpers the rules share.
//!
//! Pattern: Test helper (plain functions; a setup that fails is a failure of the rule, never a panic).

use crate::fixture_values::DeclaredForm;
use fs_interfaces::module::{AnsweredType, ServedKey, TargetType};
use std::cell::RefCell;

use fs_interfaces::formsource_capnp::form_source;

use crate::FormSourceFixture;

pub(crate) use super::cx_page::{page_as, page_of};

/// The failed and the skipped rules of a run; empty `failures` means conformant.
///
/// `#[non_exhaustive]`: only the run builds it.
///
/// ```compile_fail,E0639
/// let _ = fs_module::conformance::Report { failures: vec![], skipped: vec![], checked: 0 };
/// ```
#[derive(Debug, Default)]
#[non_exhaustive]
pub struct Report {
    /// Rules that failed.
    pub failures: Vec<String>,
    /// Rules a fixture could not set up; not a failure, but not proven either.
    pub skipped: Vec<String>,
    /// How many checks ran.
    pub checked: usize,
}

/// Pattern: Value Object - one way to records: a declared form, with its type named or not.
pub(crate) struct Reach {
    pub form: DeclaredForm,
    pub kind: Option<TargetType>,
}

impl Reach {
    /// The line of a row; a named type is said, so two entries of one form are told apart.
    pub(crate) fn row(&self, text: &str) -> String {
        match &self.kind {
            Some(kind) => format!("{text} ({} of {})", self.form.key, kind.as_str()),
            None => text.to_owned(),
        }
    }
}

pub(crate) struct Cx<'a> {
    pub fx: &'a dyn FormSourceFixture,
    pub src: form_source::Client,
    pub report: Report,
    /// Every refusal seen so far (an exception text or an answer); rule 14 checks the shape of all of them.
    pub seen: RefCell<Vec<Seen>>,
}

/// A refusal as it came in: an RPC exception (its text) or an `invoke` answer with `failed = true`.
#[derive(Debug)]
pub(crate) enum Seen {
    Exception(String),
    Answer(Answer),
}

/// One record of a page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Row {
    pub id: String,
    pub may: Vec<String>,
    pub values: Vec<(String, String)>,
    pub hidden: Vec<String>,
    /// The wire `revision`, empty = none.
    pub revision: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Page {
    pub rows: Vec<Row>,
    pub total: u64,
    pub has_total: bool,
    pub estimate: u64,
    pub has_estimate: bool,
    pub set_may: Vec<String>,
    pub next: Vec<u8>,
    pub answered: AnsweredType,
}

#[derive(Debug, Default)]
pub(crate) struct Answer {
    pub failed: bool,
    pub kind: String,
    pub title: String,
    pub status: u16,
    pub record: String,
    pub text: String,
}

impl<'a> Cx<'a> {
    pub(crate) fn new(fx: &'a dyn FormSourceFixture) -> Self {
        Self {
            fx,
            src: fx.client(),
            report: Report::default(),
            seen: RefCell::default(),
        }
    }

    pub(crate) fn ensure(&mut self, ok: bool, rule: &str) {
        self.report.checked += 1;
        if !ok {
            self.report.failures.push(rule.to_owned());
        }
    }

    /// An RPC exception that names the problem kind `form-source-<kind>` as a whole word (not a part of a longer name).
    pub(crate) fn names(&self, e: &capnp::Result<impl Sized>, kind: &str) -> bool {
        let Some(text) = e.as_ref().err().map(ToString::to_string) else {
            return false;
        };
        self.seen.borrow_mut().push(Seen::Exception(text.clone()));
        has_word(&text, &format!("form-source-{kind}"))
    }

    pub(crate) fn skip(&mut self, rule: &str) {
        self.report.skipped.push(rule.to_owned());
    }

    /// The forms a caller that names no type reaches: of two types under one form only the first declared (rows T read
    /// the others).
    pub(crate) fn forms(&self) -> Vec<DeclaredForm> {
        let mut seen: Vec<ServedKey> = Vec::new();
        let mut reached = self.fx.forms();
        reached.retain(|f| {
            let Some(key) = served_key(f) else {
                return true;
            };
            let shadowed = seen.iter().any(|k| k.same_form(&key));
            seen.push(key);
            !shadowed
        });
        reached
    }

    pub(crate) async fn page(
        &self,
        form: &str,
        scope: &str,
        cursor: &[u8],
        limit: u32,
    ) -> capnp::Result<Page> {
        page_of(&self.src, (form, scope), cursor, limit, None).await
    }

    /// Every way the read and rights rows reach records: each form as a caller without a type gets it, and, from a
    /// service that reads `type`, EVERY typed entry with its type named.
    pub(crate) fn reaches(&self) -> Vec<Reach> {
        let mut all: Vec<Reach> = self
            .forms()
            .into_iter()
            .map(|form| Reach { form, kind: None })
            .collect();
        if self.fx.reads_source_type() {
            all.extend(self.fx.forms().into_iter().filter_map(|form| {
                let kind = Some(form.source_type.clone()?);
                Some(Reach { form, kind })
            }));
        }
        all
    }

    /// One page of what `reach` names.
    pub(crate) async fn page_at(
        &self,
        reach: &Reach,
        cursor: &[u8],
        limit: u32,
    ) -> capnp::Result<Page> {
        let asked = (reach.form.key.as_str(), reach.form.scope.as_str());
        page_as(&self.src, asked, cursor, limit, None, reach.kind.as_ref()).await
    }

    /// All records of a form, by walking with `limit` (guarded).
    pub(crate) async fn walk(
        &self,
        form: &str,
        scope: &str,
        limit: u32,
    ) -> capnp::Result<Vec<Row>> {
        let pages = self.pages((form, scope), limit, None).await?;
        Ok(pages.into_iter().flat_map(|p| p.rows).collect())
    }

    /// [`walk`](Cx::walk) of what `reach` names.
    pub(crate) async fn walk_at(&self, reach: &Reach, limit: u32) -> capnp::Result<Vec<Row>> {
        let asked = (reach.form.key.as_str(), reach.form.scope.as_str());
        let pages = self.pages(asked, limit, reach.kind.as_ref()).await?;
        Ok(pages.into_iter().flat_map(|p| p.rows).collect())
    }

    /// Every page of a walk with `limit` (guarded).
    pub(crate) async fn pages(
        &self,
        asked: (&str, &str),
        limit: u32,
        kind: Option<&TargetType>,
    ) -> capnp::Result<Vec<Page>> {
        let (mut pages, mut cursor) = (Vec::new(), Vec::new());
        for _ in 0..10_000 {
            let p = page_as(&self.src, asked, &cursor, limit, None, kind).await?;
            if p.rows.is_empty() && !p.next.is_empty() {
                return Err(capnp::Error::failed(
                    "an empty page with a next cursor".into(),
                ));
            }
            cursor.clone_from(&p.next);
            pages.push(p);
            if cursor.is_empty() {
                return Ok(pages);
            }
        }
        Err(capnp::Error::failed("the cursor never ends".into()))
    }

    pub(crate) async fn invoke(
        &self,
        command: &str,
        record: &str,
        args: &[(&str, &str)],
    ) -> capnp::Result<Answer> {
        let mut req = self.src.invoke_request();
        {
            let mut p = req.get();
            p.set_command(command);
            p.set_record(record);
            let mut list = p.init_args(u32::try_from(args.len()).unwrap_or(0));
            for (i, (k, v)) in (0u32..).zip(args) {
                let mut a = list.reborrow().get(i);
                a.set_path(k);
                a.set_text(v);
            }
        }
        let answer = req.send().promise.await?;
        let a = answer.get()?;
        let prob = a.get_problem()?;
        let answer = Answer {
            failed: a.get_failed(),
            kind: prob.get_type()?.to_string()?,
            title: prob.get_title()?.to_string()?,
            status: prob.get_status(),
            record: a.get_result()?.get_record()?.to_string()?,
            text: a.get_result()?.get_text()?.to_string()?,
        };
        if answer.failed {
            self.seen.borrow_mut().push(Seen::Answer(Answer {
                kind: answer.kind.clone(),
                title: answer.title.clone(),
                record: answer.record.clone(),
                text: answer.text.clone(),
                ..answer
            }));
        }
        Ok(answer)
    }
}

/// `word` stands in `text` not as the start of a longer name (`form-source-unknown-form-x` is not `form-source-unknown-form`).
pub(crate) fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(i, _)| {
        !text[i + word.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

pub(crate) const NOWHERE: &str = "zz-no-such";

pub(crate) fn refused(a: &Answer, kind: &str, status: u16) -> bool {
    a.failed && a.kind == format!("form-source-{kind}") && a.status == status
}

pub(crate) async fn first_record(cx: &Cx<'_>) -> Option<String> {
    let f = cx.forms().into_iter().next()?;
    cx.page(&f.key, &f.scope, &[], 1)
        .await
        .ok()?
        .rows
        .into_iter()
        .next()
        .map(|r| r.id)
}

/// The served key of a declared form; `None` without a type or with a key that is none (rule 2 reports that).
pub(crate) fn served_key(form: &DeclaredForm) -> Option<ServedKey> {
    ServedKey::new(form.source_type.clone()?, &form.key)
}
