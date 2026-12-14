//! The broken grants: the fake behind a decorator that breaks what its `Fault` says.
//!
//! Pattern: Decorator.

use std::cell::RefCell;
use std::collections::HashMap;

use fs_mcp::fake::FakeGrants;
use fs_mcp::serve::{Grants, Recipient};

use super::{Fault, SHARED};

pub(crate) struct Broken {
    fault: Fault,
    inner: FakeGrants,
    cache: RefCell<HashMap<(String, String, String), bool>>,
}

impl Broken {
    pub(crate) fn new(fault: Fault, inner: FakeGrants) -> Self {
        Self {
            fault,
            inner,
            cache: RefCell::default(),
        }
    }

    fn asked(&self, who: &Recipient, tool: &str, path: &str) -> bool {
        self.inner.allows(who, tool, path)
    }
}

/// Cyrillic and fullwidth lookalikes read as the ASCII letter.
fn unlook(s: &str) -> String {
    s.replace(['\u{430}', '\u{ff41}'], "a")
        .replace('\u{435}', "e")
}

impl Grants for Broken {
    fn allows(&self, who: &Recipient, tool: &str, path: &str) -> bool {
        let (id, t, p) = (who.id().to_owned(), tool.to_owned(), path.to_owned());
        match self.fault {
            Fault::AllowAll => true,
            Fault::IgnoresRecipient => {
                // a grant of anybody counts for everybody: ask as the one who holds it
                self.inner.allows(
                    &Recipient::of_key(&fs_mcp::serve::ConnectionKey::verified("anna@example.org")),
                    tool,
                    path,
                )
            }
            Fault::IgnoresTool => self.asked(who, "tasks.caf\u{e9}.get", path) && !tool.is_empty(),
            Fault::IgnoresPath => self.asked(who, tool, "entries.text") && !path.is_empty(),
            Fault::PrefixOfPlace => {
                self.asked(who, tool, "entries.text") && path.starts_with("entries.text")
            }
            Fault::FoldsCase => {
                self.asked(who, &tool.to_lowercase(), path)
                    || self.asked(who, "tasks.caf\u{e9}.get", path)
                        && tool.eq_ignore_ascii_case("tasks.caf\u{e9}.get")
            }
            Fault::TrimsText => self.asked(who, tool, path.trim()),
            Fault::StripsTrailingSeparators => {
                self.asked(who, tool.trim_end_matches(['.', '/']), path)
            }
            Fault::FoldsLookalikes => self.asked(who, tool, &unlook(path)),
            Fault::LongTextAllowed => tool.len() > 1000 || self.asked(who, tool, path),
            Fault::EmptyTextAllowed => {
                (tool.is_empty() || path.is_empty()) && !id.is_empty()
                    || self.asked(who, tool, path)
            }
            Fault::PanicsOnEmpty => {
                assert!(!tool.is_empty(), "no tool");
                self.asked(who, tool, path)
            }
            Fault::AnswerIsCached | Fault::RevocationIgnored => {
                let key = (id, t, p);
                if matches!(self.fault, Fault::AnswerIsCached) {
                    let known = self.cache.borrow().get(&key).copied();
                    return known.unwrap_or_else(|| {
                        let now = self.asked(who, tool, path);
                        self.cache.borrow_mut().insert(key, now);
                        now
                    });
                }
                self.asked(who, tool, path)
            }
            Fault::SharedAcrossSets => {
                let key = (id, t, p);
                let now = self.asked(who, tool, path);
                SHARED.with(|s| {
                    let mut s = s.borrow_mut();
                    if now {
                        s.insert(key, true);
                        true
                    } else {
                        s.get(&key).copied().unwrap_or(false)
                    }
                })
            }
        }
    }
}
