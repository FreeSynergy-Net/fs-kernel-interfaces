//! From the typed catalog to the declared values the host and the module read (`DeclaredCommand`, `DeclaredKind`).
//!
//! Pattern: Adapter (the catalog says what the file says; the declared values are what the checks and the host work with).

use super::ModuleCatalog;
use super::command::{CallerLimit, CatalogCommand};
use super::kind::CatalogKind;
use super::kind_rows::{CatalogAbsent, CatalogRule, CatalogSet};
use super::param::CatalogParam;
use super::words::TextName;
use crate::declared::{Choice, CommandKind, DeclaredCommand, Param};
use crate::rules_json::DeclaredRule;
use crate::sets::{Absent, DeclaredKind, JoinedSet};
use fs_kernel_interfaces::module::BlobDecl;
use fs_kernel_interfaces::object::{CheckedName, CommandKey};
use fs_kernel_storage::ByteCount;

fn name(text: Option<&TextName>) -> Option<String> {
    text.map(ToString::to_string)
}

impl CatalogParam {
    /// The parameter as the dialog and the wrapper read it.
    #[must_use]
    pub fn declared(&self) -> Param {
        let mut p = Param::new(self.path.as_str());
        p.required = self.required;
        p.kind.clone_from(&self.kind);
        p.min = self.min;
        p.max = self.max;
        p.order = self.order;
        p.choices = self
            .choices
            .iter()
            .map(|c| Choice::new(c.value.clone(), c.label.as_str()))
            .collect();
        p.group = name(self.group.as_ref());
        p.label = name(self.label.as_ref());
        p.hint = name(self.hint.as_ref());
        p.default = self
            .default
            .iter()
            .map(super::DefaultValue::as_text)
            .collect();
        p.repeats = self.repeats;
        p.context = self.context.as_ref().map(ToString::to_string);
        p.source.clone_from(&self.source);
        p.sees = self.sees.as_ref().map(ToString::to_string);
        p.field = self.field.as_ref().map(|f| f.as_str().to_owned());
        p
    }
}

impl CatalogCommand {
    /// The command as the host reads it; `kind` says whether it works on one record or on the set (a catalog does not say).
    #[must_use]
    pub fn declared(&self, kind: CommandKind) -> DeclaredCommand {
        let mut c = DeclaredCommand::new(self.capability.clone(), kind);
        c.label = name(self.label.as_ref());
        c.params = self.params.iter().map(CatalogParam::declared).collect();
        c.access.clone_from(&self.access);
        c.revert.clone_from(&self.revert);
        c.question = name(self.question.as_ref());
        c.one_of = self
            .one_of
            .iter()
            .map(|g| g.iter().map(ToString::to_string).collect())
            .collect();
        c.object = Some(self.object.as_str().to_owned());
        c.activity = Some(self.activity.to_string());
        c.human_only = self.limit == Some(CallerLimit::HumanOnly);
        c.seat_only = self.limit == Some(CallerLimit::SeatOnly);
        c.reads = self.reads.as_ref().map(|r| r.as_str().to_owned());
        c.import = self.import;
        c.expect = self.expect.clone();
        c.blob = self.blob.and_then(|b| {
            BlobDecl::new(
                ByteCount::new(b.max_bytes),
                std::time::Duration::from_secs(b.deadline_secs),
            )
            .ok()
        });
        c
    }
}

impl CatalogKind {
    /// The kind as the checks read it (`check_sets`, `check_kind_names`, the host).
    #[must_use]
    pub fn declared(&self) -> DeclaredKind {
        let mut k = DeclaredKind::new(self.kind.clone());
        k.sets = self
            .sets
            .iter()
            .map(|s: &CatalogSet| JoinedSet {
                name: s.name.to_string(),
                version: s.version,
            })
            .collect();
        k.absent = self
            .absent
            .iter()
            .map(|a: &CatalogAbsent| Absent {
                function: a.function.as_str().to_owned(),
                reason: a.reason.to_string(),
            })
            .collect();
        k.names = self.names.as_ref().map(|n| n.as_str().to_owned());
        k.object.clone_from(&self.object);
        k.owned.clone_from(&self.owned);
        k.rules = self
            .rules
            .iter()
            .map(|r: &CatalogRule| DeclaredRule {
                word: r.word.clone(),
                says: r.says.to_string(),
                spec: r.condition.clone(),
            })
            .collect();
        k
    }
}

impl ModuleCatalog {
    /// The commands as the host reads them; `kind_of(key)` says on what each works (a catalog does not).
    pub fn declared_commands(
        &self,
        kind_of: impl Fn(&CommandKey) -> CommandKind,
    ) -> Vec<DeclaredCommand> {
        self.commands
            .iter()
            .map(|c| c.declared(kind_of(&c.capability)))
            .collect()
    }

    /// The kinds as the checks read them, in the order of the file.
    #[must_use]
    pub fn declared_kinds(&self) -> Vec<DeclaredKind> {
        self.kinds.iter().map(CatalogKind::declared).collect()
    }
}
