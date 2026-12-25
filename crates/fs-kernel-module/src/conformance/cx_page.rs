//! The `page` call of the suite: one request on the wire, read back as [`Page`].
//!
//! Pattern: Facade (the rows ask for a page, the wire builder stays here).

use fs_kernel_interfaces::common_capnp::condition_spec;
use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::module::{AnsweredType, TargetType};
use fs_kernel_interfaces::object::ConditionSpec;

use super::cx::{Page, Row};

/// One `page` call on `client`, with or without a `where`, naming no type (the caller of before).
pub(crate) async fn page_of(
    client: &form_source::Client,
    asked: (&str, &str),
    cursor: &[u8],
    limit: u32,
    filter: Option<&ConditionSpec>,
) -> capnp::Result<Page> {
    page_as(client, asked, cursor, limit, filter, None).await
}

/// [`page_of`] for a source that names its type.
pub(crate) async fn page_as(
    client: &form_source::Client,
    (form, scope): (&str, &str),
    cursor: &[u8],
    limit: u32,
    filter: Option<&ConditionSpec>,
    source_type: Option<&TargetType>,
) -> capnp::Result<Page> {
    let mut req = client.page_request();
    {
        let mut p = req.get();
        p.set_form(form);
        p.set_scope(scope);
        p.set_limit(limit);
        if let Some(kind) = source_type {
            p.set_type(kind.as_str());
        }
        p.reborrow().init_cursor().set_opaque(cursor);
        if let Some(spec) = filter {
            put_spec(p.init_where(), spec);
        }
    }
    let answer = req.send().promise.await?;
    let a = answer.get()?;
    let pg = a.get_page()?;
    let texts = |l: capnp::text_list::Reader<'_>| {
        l.iter()
            .map(|t| Ok(t?.to_string()?))
            .collect::<capnp::Result<Vec<_>>>()
    };
    let mut rows = Vec::new();
    for r in pg.get_records()? {
        let values = r
            .get_values()?
            .iter()
            .map(|v| Ok((v.get_path()?.to_string()?, v.get_text()?.to_string()?)))
            .collect::<capnp::Result<_>>()?;
        let hidden = r
            .get_hidden()?
            .iter()
            .map(|h| Ok(h.get_path()?.to_string()?))
            .collect::<capnp::Result<_>>()?;
        rows.push(Row {
            id: r.get_id()?.to_string()?,
            may: texts(r.get_may()?)?,
            values,
            hidden,
            revision: r.get_revision()?.to_string()?,
            kind: r.get_kind()?.to_string()?,
        });
    }
    Ok(Page {
        rows,
        total: pg.get_total(),
        has_total: pg.get_has_total(),
        estimate: pg.get_total_estimated(),
        has_estimate: pg.get_has_estimate(),
        set_may: texts(pg.get_may()?)?,
        next: a.get_next()?.get_opaque()?.to_vec(),
        answered: AnsweredType::read(a.get_type()?.to_str()?),
    })
}

fn put_spec(mut out: condition_spec::Builder<'_>, spec: &ConditionSpec) {
    out.set_kind(spec.kind.as_str());
    let mut args = out
        .reborrow()
        .init_args(u32::try_from(spec.args.len()).unwrap_or(u32::MAX));
    for (i, v) in (0u32..).zip(&spec.args) {
        let mut a = args.reborrow().get(i);
        a.set_path(v.path.as_str());
        a.set_text(v.text.as_str());
    }
    let mut parts = out.init_parts(u32::try_from(spec.parts.len()).unwrap_or(u32::MAX));
    for (i, part) in (0u32..).zip(&spec.parts) {
        put_spec(parts.reborrow().get(i), part);
    }
}
