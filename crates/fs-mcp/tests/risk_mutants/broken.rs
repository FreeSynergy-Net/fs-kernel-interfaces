//! The broken source: the fake behind a decorator that breaks what its `Fault` says.
//!
//! Pattern: Decorator.

use std::cell::Cell;

use fs_kernel_mcp::fake::FakeRisk;
use fs_kernel_mcp::{Mark, RiskClass, RiskSource, Target, ToolRelease};

use super::Fault;

pub(crate) struct Broken {
    fault: Fault,
    inner: FakeRisk,
    asked: Cell<u32>,
}

fn read() -> Mark {
    Mark {
        class: RiskClass::Read,
        capability: None,
        resource: false,
        reason: None,
    }
}

impl Broken {
    pub(crate) fn new(fault: Fault, inner: FakeRisk) -> Self {
        Self {
            fault,
            inner,
            asked: Cell::new(0),
        }
    }

    /// The listed target whose key `matches` the key that was asked for.
    fn found(&self, asked: &Target, matches: impl Fn(&str, &str) -> bool) -> Option<Target> {
        self.inner
            .targets()
            .into_iter()
            .find(|t| matches(t.as_str(), asked.as_str()))
    }
}

impl RiskSource for Broken {
    fn mark(&self, target: &Target) -> Option<Mark> {
        self.asked.set(self.asked.get() + 1);
        let honest = self.inner.mark(target);
        match self.fault {
            Fault::UnknownIsRead | Fault::DownSourceAnswersRead => honest.or_else(|| Some(read())),
            Fault::CaseInsensitiveLookup => honest.or_else(|| {
                self.found(target, str::eq_ignore_ascii_case)
                    .and_then(|t| self.inner.mark(&t))
            }),
            Fault::PrefixLookup => honest.or_else(|| {
                self.found(target, |a, b| b.starts_with(a))
                    .and_then(|t| self.inner.mark(&t))
            }),
            Fault::TrimmedLookup => honest.or_else(|| {
                self.found(target, |a, b| a == b.trim())
                    .and_then(|t| self.inner.mark(&t))
            }),
            Fault::FlakyMark => honest.map(|mut m| {
                if self.asked.get() & 1 == 0 {
                    m.class = RiskClass::Destructive;
                }
                m
            }),
            Fault::PanicsOnEmptyPart => {
                assert!(target.as_str() != "/.", "no part");
                honest
            }
            _ => honest,
        }
    }

    fn release(&self, target: &Target) -> Option<String> {
        match self.fault {
            Fault::InventsRelease => self
                .inner
                .release(target)
                .or_else(|| Some("invented".to_owned())),
            Fault::BlankReason => self.inner.release(target).map(|_| "  ".to_owned()),
            _ => self.inner.release(target),
        }
    }

    fn format(&self, target: &Target) -> Option<String> {
        match self.fault {
            Fault::InventsFormat => self
                .inner
                .format(target)
                .or_else(|| Some("markdown".to_owned())),
            _ => self.inner.format(target),
        }
    }

    fn tool_release(&self, _: &Target) -> Option<ToolRelease> {
        match self.fault {
            Fault::InventsToolRelease => Some(ToolRelease {
                reason: "made up".to_owned(),
                source: "x".to_owned(),
                paths: vec![],
            }),
            _ => None,
        }
    }

    fn targets(&self) -> Vec<Target> {
        let mut all = self.inner.targets();
        match self.fault {
            Fault::PhantomTarget => all.push(Target::item("zzphantom", "Ghost", "boo")),
            Fault::ListsWhenEmpty if all.is_empty() => {
                all.push(Target::item("zzphantom", "Ghost", "boo"));
            }
            Fault::FlakyList => {
                self.asked.set(self.asked.get() + 1);
                if self.asked.get() & 1 == 0 {
                    all.pop();
                }
            }
            _ => {}
        }
        all
    }
}
