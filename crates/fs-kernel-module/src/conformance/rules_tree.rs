//! The rows TC1-TC6 of the cursor of a tree (`TreeAsk.after`, level 3): it goes on, and it is bound to the asker and the ask.
//!
//! Pattern: Template Method (fixed rows; the fixture's [`TreeCase`] supplies the tree and the second asker).

use fs_kernel_interfaces::formsource_capnp::form_source;

use super::cx::Cx;
use crate::TreeCase;

/// What the rows read of an answer: the root, its children and `more`.
struct Seen {
    id: String,
    children: Vec<String>,
    more: String,
}

async fn tree(
    client: &form_source::Client,
    c: &TreeCase,
    (root, everything, after): (&str, bool, &str),
) -> capnp::Result<Seen> {
    let mut req = client.tree_request();
    {
        let mut ask = req.get().init_ask();
        ask.set_kind(c.kind.as_str());
        ask.set_root(root);
        ask.set_form(c.form.as_str());
        ask.set_depth(1);
        ask.set_after(after);
        ask.init_asked().set_everything(everything);
    }
    let answer = req.send().promise.await?;
    let node = answer.get()?.get_root()?;
    Ok(Seen {
        id: node.get_id()?.to_string()?,
        children: node
            .get_children()?
            .iter()
            .map(|n| Ok(n.get_id()?.to_string()?))
            .collect::<capnp::Result<_>>()?,
        more: node.get_more()?.to_string()?,
    })
}

pub(crate) async fn cursor(cx: &mut Cx<'_>) {
    let Some(c) = cx.fx.tree() else {
        cx.skip("TC1-TC6 tree cursor: tree not declared");
        return;
    };
    let first = tree(&cx.src, &c, (&c.root, true, "")).await;
    let Some(first) = first.ok().filter(|f| !f.more.is_empty()) else {
        cx.ensure(false, "TC1 setup: the root has more children than given");
        return;
    };
    let next = tree(&cx.src, &c, (&c.root, true, &first.more)).await;
    cx.ensure(
        next.is_ok_and(|n| {
            n.id == c.root
                && !n.children.is_empty()
                && n.children.iter().all(|id| !first.children.contains(id))
        }),
        "TC2 going on answers the same root with the next children",
    );
    // The second asker and the other root are fine without a cursor, so a refusal below is about the cursor.
    let asker = tree(&c.asker, &c, (&c.root, true, "")).await;
    let other = tree(&cx.src, &c, (&c.other_root, true, "")).await;
    let nothing = tree(&cx.src, &c, (&c.root, false, "")).await;
    cx.ensure(
        asker.is_ok() && other.is_ok() && nothing.is_ok() && c.other_root != c.root,
        "TC1 setup: asker, other root and other `asked` can be read from the start",
    );
    let owner = cx.src.clone();
    let more = first.more.as_str();
    for (row, client, root, everything, after) in [
        ("TC3 another asker", &c.asker, &c.root, true, more),
        ("TC4 another root", &owner, &c.other_root, true, more),
        ("TC5 another `asked`", &owner, &c.root, false, more),
        (
            "TC6 an unreadable cursor",
            &owner,
            &c.root,
            true,
            "zz-no-such",
        ),
    ] {
        let r = tree(client, &c, (root, everything, after)).await;
        let ok = cx.names(&r, "bad-arguments");
        cx.ensure(ok, &format!("{row}: `bad-arguments`"));
    }
}
