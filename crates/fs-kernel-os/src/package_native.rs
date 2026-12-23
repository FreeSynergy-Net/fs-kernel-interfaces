//! Pattern: Template Method - the rules around ONE [`PackageSystem`]: the file is what the command names BEFORE the package
//! manager sees it, the system must be at that version AFTER a run that said it went well, a way back only to what the last
//! switch replaced, several packages in one run, and put back what was switched when not all arrive.
//!
//! Moved from `fs-lib-package-command` (`Native`, `commit`), which dissolved in the kernel wave (decision 24.12.2026). Pure rules:
//! this file touches no file and starts no program, the package system does. The door of a command (text is not believed,
//! arguments, transactions of a connection) stays in `fs-module-packages`.
//!
//! The fact of the way back is kept in memory only: a way back belongs to the same run, and without the fact nothing is ever taken
//! away. Going back to an older version is the person's decision and never done here.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{Order, OsRefusal, PackageName, PackageSystem, Prepared, Presence, Privilege, RootRun};

/// The rules of a package system, around any [`PackageSystem`].
pub struct Native<S: PackageSystem> {
    system: S,
    replaced: Mutex<BTreeMap<String, Presence>>,
}

/// What a package was before a commit.
struct Start {
    before: Presence,
    earlier: Option<Presence>,
}

impl<S: PackageSystem + std::fmt::Debug> std::fmt::Debug for Native<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Native")
            .field("system", &self.system)
            .finish_non_exhaustive()
    }
}

/// Whether `now` says the package is installed at exactly `order`'s version.
fn is_at(now: &Presence, order: &Order<'_>) -> bool {
    *now == Presence::present(&order.version().to_string())
}

impl<S: PackageSystem> Native<S> {
    /// The rules around `system`.
    #[must_use]
    pub fn new(system: S) -> Self {
        Self {
            system,
            replaced: Mutex::default(),
        }
    }

    /// The package system, for what it can do beside the commands.
    #[must_use]
    pub fn system(&self) -> &S {
        &self.system
    }

    /// What is there under `name`.
    ///
    /// # Errors
    /// The system cannot be asked: that is never answered as [`Presence::Absent`].
    pub fn state(&self, name: &PackageName) -> Result<Presence, OsRefusal> {
        self.system.state(name)
    }

    /// The file of `order`, ready and proven to hold what the command names (M14).
    fn ready<'a>(&'a self, order: &Order<'_>) -> Result<Box<dyn Prepared + 'a>, OsRefusal> {
        crate::package_system::ready(&self.system, order)
    }

    /// Looks at the ordered file without changing anything: it holds what the command names.
    ///
    /// # Errors
    /// It is not what was ordered, or cannot be read.
    pub fn look(&self, order: &Order<'_>) -> Result<(), OsRefusal> {
        self.system.look(order)
    }

    /// Switches to the ordered version AND keeps what it replaces as the fact of the way back. When the fact cannot be kept,
    /// nothing is switched; a switch that fails and changes nothing leaves the earlier fact.
    ///
    /// # Errors
    /// The refusal of the system; `cancelled` when the staged file was withdrawn.
    pub fn place(&self, order: &Order<'_>, privilege: &dyn Privilege) -> Result<(), OsRefusal> {
        // a system that cannot be asked is not changed: nothing would say what the way back may do
        let before = self.system.state(order.name())?;
        let earlier = self.replaced(order.name());
        self.keep(order.name(), Some(before.clone()));
        match self.system.apply(order, RootRun::new(privilege)) {
            Ok(()) => match self.system.state(order.name()) {
                Ok(now) if is_at(&now, order) => Ok(()),
                _ => Err(OsRefusal::failed("not-as-asked")),
            },
            Err(refused) => {
                // a run that changed nothing leaves the earlier fact; one that did, or cannot be asked about, keeps the new
                if self
                    .system
                    .state(order.name())
                    .is_ok_and(|now| now == before)
                {
                    self.keep(order.name(), earlier);
                }
                Err(refused)
            }
        }
    }

    /// The versions of `name` the system keeps beside the active one.
    ///
    /// # Errors
    /// The record cannot be read.
    pub fn kept(&self, name: &PackageName) -> Result<Vec<crate::Version>, OsRefusal> {
        self.system.kept(name)
    }

    /// A DOWNGRADE to a kept older version, chosen by the person. It is never called by [`Native::commit`] or its put-back: a failed
    /// run never ends on an older version. The version must be one the system says it keeps; the kind re-checks its proof.
    ///
    /// # Errors
    /// `NotFound` when the version is not kept; the refusal of the system (`Unsupported` by default).
    pub fn downgrade(
        &self,
        name: &PackageName,
        to: &crate::Version,
        privilege: &dyn Privilege,
    ) -> Result<(), OsRefusal> {
        if !self.system.kept(name)?.contains(to) {
            return Err(OsRefusal::not_found("version-not-kept"));
        }
        let before = self.system.state(name)?;
        self.keep(name, Some(before));
        self.system.downgrade(name, to, RootRun::new(privilege))?;
        self.system.settle(name, to)
    }

    /// Switches all `orders` in ONE run of the system, keeping the fact of each as [`Native::place`] does. `None`: the system
    /// cannot, and they are placed one by one.
    pub fn place_together(
        &self,
        orders: &[Order<'_>],
        privilege: &dyn Privilege,
    ) -> Option<Result<(), OsRefusal>> {
        let tool = self.system.together()?;
        Some(self.at_once(tool, orders, privilege))
    }

    fn at_once(
        &self,
        tool: &dyn crate::Together,
        orders: &[Order<'_>],
        privilege: &dyn Privilege,
    ) -> Result<(), OsRefusal> {
        let files = orders
            .iter()
            .map(|o| self.ready(o))
            .collect::<Result<Vec<_>, _>>()?;
        let operands = files
            .iter()
            .map(|f| f.operand().ok_or_else(|| OsRefusal::failed("no-operand")))
            .collect::<Result<Vec<_>, _>>()?;
        if orders.iter().any(|o| o.staged().withdrawn()) {
            return Err(OsRefusal::cancelled());
        }
        for order in orders {
            let before = self.system.state(order.name())?;
            self.keep(order.name(), Some(before));
        }
        tool.install(&operands, RootRun::new(privilege))
    }

    /// Makes the system `to`. Only the commands behind their rules call this: the way back goes only to what the last switch replaced.
    ///
    /// # Errors
    /// The system cannot go there.
    pub fn go_back(
        &self,
        name: &PackageName,
        to: &Presence,
        privilege: &dyn Privilege,
    ) -> Result<(), OsRefusal> {
        match to {
            Presence::Absent if self.system.state(name)? == Presence::Absent => Ok(()),
            Presence::Absent => self.take_away(name, privilege),
            Presence::Present(_) | Presence::Unknown => Err(OsRefusal::forbidden("not-restored")),
        }
    }

    /// Takes the package away; only a name that is installed exactly so reaches the package manager. The person's data is never touched.
    ///
    /// # Errors
    /// `not-found`, or the refusal of the system.
    pub fn remove(&self, name: &PackageName, privilege: &dyn Privilege) -> Result<(), OsRefusal> {
        if self.system.state(name)? == Presence::Absent {
            return Err(OsRefusal::not_found("not-installed"));
        }
        self.take_away(name, privilege)
    }

    /// A removal that says it went well must have taken the package away; else it is told and the fact stays.
    fn take_away(&self, name: &PackageName, privilege: &dyn Privilege) -> Result<(), OsRefusal> {
        self.system.remove(name, RootRun::new(privilege))?;
        match self.system.state(name) {
            Ok(Presence::Absent) => Ok(()),
            _ => Err(OsRefusal::failed("not-as-asked")),
        }
    }

    /// The fact of the way back: what the last switch replaced; `None`: nothing is known, so there is no way back.
    #[must_use]
    pub fn replaced(&self, name: &PackageName) -> Option<Presence> {
        self.facts().get(name.as_str()).cloned()
    }

    /// Keeps the fact; `None` drops it.
    pub fn keep(&self, name: &PackageName, fact: Option<Presence>) {
        match fact {
            Some(state) => self.facts().insert(name.as_str().to_owned(), state),
            None => self.facts().remove(name.as_str()),
        };
    }

    fn facts(&self) -> MutexGuard<'_, BTreeMap<String, Presence>> {
        self.replaced.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Pattern: Unit of Work - applies `orders` as one commit: every item is checked again, all are switched, and when not all
    /// arrive what was switched is put back. Answers what was applied, `name=version` each.
    ///
    /// # Errors
    /// `cancelled` when any offer was withdrawn; the refusal of the first failing step; `failed` naming where every package stands
    /// when something could not be put back.
    pub fn commit(
        &self,
        orders: &[Order<'_>],
        privilege: &dyn Privilege,
    ) -> Result<String, OsRefusal> {
        let withdrawn = || orders.iter().any(|o| o.staged().withdrawn());
        if withdrawn() {
            return Err(OsRefusal::cancelled());
        }
        // nothing is switched before every item passed again
        for order in orders {
            self.look(order)?;
        }
        let start = orders
            .iter()
            .map(|o| {
                Ok(Start {
                    before: self.system.state(o.name())?,
                    earlier: self.replaced(o.name()),
                })
            })
            .collect::<Result<Vec<_>, OsRefusal>>()?;
        match self
            .switch(orders, &withdrawn, privilege)
            .and_then(|()| self.arrived(orders))
        {
            Ok(()) => Ok(list(
                orders.iter().map(|o| (o.name(), o.version().to_string())),
            )),
            Err(why) => Err(self.put_back(orders, &start, why, privilege)),
        }
    }

    fn switch(
        &self,
        orders: &[Order<'_>],
        cancel: &dyn Fn() -> bool,
        privilege: &dyn Privilege,
    ) -> Result<(), OsRefusal> {
        if cancel() {
            return Err(OsRefusal::cancelled());
        }
        if let Some(at_once) = self.place_together(orders, privilege) {
            return at_once;
        }
        for order in orders {
            if cancel() {
                return Err(OsRefusal::cancelled());
            }
            self.place(order, privilege)?;
        }
        Ok(())
    }

    /// Every package is at its version, whatever the run said.
    fn arrived(&self, orders: &[Order<'_>]) -> Result<(), OsRefusal> {
        let there = |o: &Order<'_>| self.system.state(o.name()).is_ok_and(|s| is_at(&s, o));
        if orders.iter().all(there) {
            Ok(())
        } else {
            Err(OsRefusal::failed("not-as-asked"))
        }
    }

    /// Puts back what was switched. All as before: the answer is `why`. Else `failed` names where every package stands; the
    /// way-back fact of a package that stays switched keeps saying what it replaced.
    fn put_back(
        &self,
        orders: &[Order<'_>],
        start: &[Start],
        why: OsRefusal,
        privilege: &dyn Privilege,
    ) -> OsRefusal {
        let as_before = |name: &PackageName, s: &Start| {
            self.system.state(name).is_ok_and(|now| now == s.before)
        };
        // again while something moves: one package may hold another
        let mut moved = true;
        while moved {
            moved = false;
            for (order, s) in orders.iter().zip(start).rev() {
                let name = order.name();
                // the rule of the way back holds here too: only to what the switch replaced
                if self.system.state(name).is_ok_and(|now| now != s.before)
                    && self.replaced(name).as_ref() == Some(&s.before)
                    && self.go_back(name, &s.before, privilege).is_ok()
                    && as_before(name, s)
                {
                    moved = true;
                }
            }
        }
        let mut all_back = true;
        for (order, s) in orders.iter().zip(start) {
            if as_before(order.name(), s) {
                // as if never switched: the fact from before holds again
                self.keep(order.name(), s.earlier.clone());
            } else {
                all_back = false;
            }
        }
        if all_back {
            return why;
        }
        let stands = list(orders.iter().map(|o| {
            let at = match self.system.state(o.name()) {
                Ok(Presence::Absent) => "absent".to_owned(),
                Ok(Presence::Present(v)) => v.as_str().to_owned(),
                Ok(Presence::Unknown) | Err(_) => "unknown".to_owned(),
            };
            (o.name(), at)
        }));
        OsRefusal::failed(&format!("not-put-back: {stands}"))
    }
}

fn list<'a>(of: impl Iterator<Item = (&'a PackageName, String)>) -> String {
    of.map(|(name, at)| format!("{}={at}", name.as_str()))
        .collect::<Vec<_>>()
        .join(" ")
}
