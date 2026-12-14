//! A license.
//!
//! Pattern: Specification on the decision standard - the license answers for itself (what may be done, with which duties).

use fs_kernel_decision::{NeedKey, Needed, Pending};

use crate::branch::Branch;
use crate::{Claim, KnownPolicies, LicenseKey, LicenseName, LicenseProblem, Override, Policy};

/// The table row an unstated license reads (an SPDX `LicenseRef`; its row permits only keeping it private).
const UNSTATED: &str = "LicenseRef-fs-unstated";

/// Pattern: Specification on the decision standard - one license of one thing: its name (an SPDX expression), the
/// recorded choice when the expression says `OR`, the claim it stands on and the personal overrides. It answers
/// [`may`](Self::may) for itself; what the rules ARE comes from the table of known policies, never from code.
#[derive(Clone, Debug)]
pub struct License {
    name: Option<LicenseName>,
    branches: Vec<Branch>,
    chosen: Option<LicenseName>,
    claim: Option<Claim>,
    overrides: Vec<Override>,
}

impl License {
    /// The license `name`, stated by `claim`, with its rules read from `known`. A license `known` has no row for allows
    /// nothing.
    #[must_use]
    pub fn named(name: LicenseName, claim: Claim, known: &dyn KnownPolicies) -> Self {
        let branches = name
            .alternatives()
            .into_iter()
            .map(|leaves| Branch::build(leaves, known))
            .collect();
        Self {
            name: Some(name),
            branches,
            chosen: None,
            claim: Some(claim),
            overrides: Vec::new(),
        }
    }

    /// Nothing was stated: the license that reads the row `LicenseRef-fs-unstated` (permits only keeping it private).
    /// With no such row, it allows nothing at all.
    #[must_use]
    pub fn unstated(claim: Claim, known: &dyn KnownPolicies) -> Self {
        let key = LicenseKey::new(UNSTATED.to_owned(), None);
        Self {
            name: None,
            branches: vec![Branch::build(vec![key], known)],
            chosen: None,
            claim: Some(claim),
            overrides: Vec::new(),
        }
    }

    /// The same license, with the alternative `branch` recorded as the one that answers.
    ///
    /// # Errors
    /// `NotAnAlternative`: `branch` is not one of the alternatives of the expression.
    pub fn choose(mut self, branch: LicenseName) -> Result<Self, LicenseProblem> {
        let mut wanted = branch.alternatives();
        let [only] = wanted.as_mut_slice() else {
            return Err(LicenseProblem::NotAnAlternative);
        };
        if !self.branches.iter().any(|b| b.leaves() == only.as_slice()) {
            return Err(LicenseProblem::NotAnAlternative);
        }
        self.chosen = Some(branch);
        Ok(self)
    }

    /// The same license, with one more personal override.
    #[must_use]
    pub fn with_override(mut self, one: Override) -> Self {
        self.overrides.push(one);
        self
    }

    /// The name, if it has one.
    #[must_use]
    pub fn name(&self) -> Option<&LicenseName> {
        self.name.as_ref()
    }

    /// The recorded choice, if the expression had one to make.
    #[must_use]
    pub fn chosen(&self) -> Option<&LicenseName> {
        self.chosen.as_ref()
    }

    /// The claim it stands on; none for a combination of several licenses.
    #[must_use]
    pub fn claim(&self) -> Option<&Claim> {
        self.claim.as_ref()
    }

    /// The personal overrides.
    #[must_use]
    pub fn overrides(&self) -> &[Override] {
        &self.overrides
    }

    /// The policy that answers: the only alternative, or the chosen one. Without a choice among several it is a
    /// not-yet that names the choice.
    pub(crate) fn answering(&self) -> Result<&Branch, Pending> {
        if let [only] = self.branches.as_slice() {
            return Ok(only);
        }
        let waiting = || Pending::missing(Needed::of(NeedKey::fixed("license.choice")));
        let chosen = self.chosen.as_ref().ok_or_else(waiting)?;
        let wanted = chosen.alternatives();
        self.branches
            .iter()
            .find(|b| wanted.as_slice() == [b.leaves().to_vec()])
            .ok_or_else(waiting)
    }

    /// The duties the license attaches to `action`: those of the answering policy; with an `OR` and no recorded choice,
    /// those of every alternative (stricter, never wider).
    pub(crate) fn duties_attached(&self, action: &crate::Action) -> Vec<crate::Duty> {
        let mut duties: Vec<crate::Duty> = match self.answering() {
            Ok(branch) => branch.policy().duties_of(action),
            Err(_) => self
                .branches
                .iter()
                .flat_map(|b| b.policy().duties_of(action))
                .collect(),
        };
        duties.sort();
        duties.dedup();
        duties
    }

    /// A license of no name and no claim made of `branch` (a combination).
    pub(crate) fn combined(branch: Branch) -> Self {
        Self {
            name: None,
            branches: vec![branch],
            chosen: None,
            claim: None,
            overrides: Vec::new(),
        }
    }

    /// The policy an export reads: the answering one, plus what passed-on overrides grant.
    pub(crate) fn export_policy(&self) -> Result<Policy, Pending> {
        let mut policy = self.answering()?.policy().clone();
        for one in self.overrides.iter().filter(|o| o.passes_on()) {
            for action in one.grants() {
                let mut permission = crate::Permission::of(crate::Rule::on(action.clone()));
                for duty in self.duties_attached(action) {
                    permission = permission.with_duty(duty);
                }
                policy = policy.permit(permission);
            }
        }
        Ok(policy)
    }
}
