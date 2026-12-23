//! The broken grants: the fake behind a decorator that breaks what its `Fault` says.
//!
//! Pattern: Decorator.

use std::cell::RefCell;
use std::collections::HashMap;

use fs_kernel_mcp::fake::FakeGrants;
use fs_kernel_mcp::serve::{ConnectionKey, Grants, PlacePath, Recipient, ToolName};

use super::{Fault, SHARED};

pub(crate) struct Broken {
    fault: Fault,
    inner: FakeGrants,
    cache: RefCell<HashMap<(String, String, String), bool>>,
}

/// The tool the grants of the probes are made for, and its place (the same texts as the kit).
const TOOL: &str = "tasks.caf\u{e9}.get";
const PATH: &str = "entries.text";

fn tool_of(text: &str) -> Option<ToolName> {
    ToolName::parse(text)
}

fn place_of(text: &str) -> Option<PlacePath> {
    PlacePath::parse(text)
}

impl Broken {
    pub(crate) fn new(fault: Fault, inner: FakeGrants) -> Self {
        Self {
            fault,
            inner,
            cache: RefCell::default(),
        }
    }

    fn asked(&self, who: &Recipient, tool: &ToolName, path: &PlacePath) -> bool {
        self.inner.allows(who, tool, path)
    }

    /// The honest answer for other texts of the same kind; a text that is no name cannot be asked and is "no".
    fn asked_text(&self, who: &Recipient, tool: &str, path: &str) -> bool {
        tool_of(tool)
            .zip(place_of(path))
            .is_some_and(|(t, p)| self.asked(who, &t, &p))
    }
}

/// Cyrillic and fullwidth lookalikes read as the ASCII letter.
fn unlook(s: &str) -> String {
    s.replace(['\u{430}', '\u{ff41}'], "a")
        .replace('\u{435}', "e")
}

impl Grants for Broken {
    fn allows(&self, who: &Recipient, tool: &ToolName, path: &PlacePath) -> bool {
        let (id, t, p) = (
            who.id().to_owned(),
            tool.as_str().to_owned(),
            path.as_str().to_owned(),
        );
        match self.fault {
            Fault::AllowAll => true,
            Fault::PanicsOnStar => {
                assert!(t != "*", "a wildcard");
                self.asked(who, tool, path)
            }
            Fault::IgnoresRecipient => {
                // a grant of anybody counts for everybody: ask as the one who holds it
                Recipient::of_key(&ConnectionKey::verified("anna@example.org"))
                    .is_some_and(|anna| self.asked(&anna, tool, path))
            }
            Fault::IgnoresTool => self.asked_text(who, TOOL, &p),
            Fault::IgnoresPath => self.asked_text(who, &t, PATH),
            Fault::PrefixOfPlace => self.asked_text(who, &t, PATH) && p.starts_with(PATH),
            Fault::CoversInside => {
                // a grant for a place counts for every place inside it (`entries` for `entries.text`)
                let mut here = p.as_str();
                loop {
                    if self.asked_text(who, &t, here) {
                        return true;
                    }
                    match here.rsplit_once('.') {
                        Some((up, _)) => here = up,
                        None => return false,
                    }
                }
            }
            Fault::FoldsCase => {
                self.asked_text(who, &t.to_lowercase(), &p)
                    || self.asked_text(who, TOOL, &p) && t.eq_ignore_ascii_case(TOOL)
            }
            Fault::TrimsSlashes => self.asked_text(who, &t, p.trim_end_matches('/')),
            Fault::StripsTrailingSeparators => {
                self.asked_text(who, t.trim_end_matches(['.', '/']), &p)
            }
            Fault::FoldsLookalikes => self.asked_text(who, &t, &unlook(&p)),
            Fault::LongTextAllowed => t.len() > 1000 || self.asked(who, tool, path),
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
