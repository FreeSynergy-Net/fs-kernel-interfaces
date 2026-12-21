//! The rows NA1-NA5 of `narrowToAi` (level 3, opt-in): the new capability is narrower, and there is no way back.
//!
//! Pattern: Template Method (fixed rows; the fixture's [`NarrowCase`] supplies the AI names and the form).

use fs_kernel_interfaces::formsource_capnp::form_source;

use super::cx::{Cx, page_of};
use crate::NarrowCase;

/// `narrowToAi(name)` on `from`: the new client, or the refusal.
async fn narrow(from: &form_source::Client, name: &str) -> capnp::Result<form_source::Client> {
    let mut req = from.narrow_to_ai_request();
    req.get().set_name(name);
    req.send().promise.await?.get()?.get_client()
}

/// The ids a client sees on the first page of the case's form.
async fn ids(client: &form_source::Client, c: &NarrowCase) -> capnp::Result<Vec<String>> {
    let page = page_of(client, (&c.form, &c.scope), b"", 0, None).await?;
    Ok(page.rows.into_iter().map(|r| r.id).collect())
}

pub(crate) async fn narrowing(cx: &mut Cx<'_>) {
    let Some(c) = cx.fx.narrowing() else {
        cx.skip("NA1-NA5 narrowToAi: not declared");
        return;
    };
    let wide = cx.src.clone();
    let (wide_ids, narrowed) = (ids(&wide, &c).await, narrow(&wide, &c.name).await);
    cx.ensure(
        narrowed.is_ok(),
        "NA1 narrowToAi answers a client for an accepted name",
    );
    let Ok(narrowed) = narrowed else { return };
    let narrow_ids = ids(&narrowed, &c).await;
    let (Ok(wide_ids), Ok(narrow_ids)) = (wide_ids, narrow_ids) else {
        cx.ensure(false, "NA2 setup: both seats can read the form");
        return;
    };
    cx.ensure(
        narrow_ids.iter().all(|id| wide_ids.contains(id)) && narrow_ids.len() < wide_ids.len(),
        "NA2 the narrowed client sees fewer records than the wide one, none of its own",
    );
    // The same name again: a refusal or the same narrow view, never more.
    let again = narrow(&narrowed, &c.name).await;
    let again_ok = match again {
        Err(_) => true,
        Ok(client) => ids(&client, &c).await.is_ok_and(|got| got == narrow_ids),
    };
    cx.ensure(
        again_ok,
        "NA3 a second narrowToAi (same name) on a narrowed client only narrows or is refused",
    );
    let other = narrow(&narrowed, &c.other_name).await;
    cx.ensure(
        c.other_name != c.name && other.is_err(),
        "NA4 narrowToAi with another name on a narrowed client is refused",
    );
    // The wide client keeps its own seat: narrowing nothing was swapped.
    cx.ensure(
        ids(&wide, &c).await.is_ok_and(|got| got == wide_ids),
        "NA5 the connection that asked keeps its seat (the wide client still sees all)",
    );
}
