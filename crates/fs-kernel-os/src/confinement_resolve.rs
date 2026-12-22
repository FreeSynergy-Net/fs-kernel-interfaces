//! Pattern: Template Method - the plan resolved the way the system resolves it, then the floors again on the REAL paths.

use std::path::{Path, PathBuf};

use crate::{ConfinementPlan, ConfinementRefused};

impl ConfinementPlan {
    /// The plan with every path replaced by what `resolve` says it really is (a way passes `canonicalize`; this crate touches no file
    /// system), and [`Self::check`] on the RESULT: a link into `/home` or `/dev/mem` is refused after resolving even if its name was clean.
    /// A path that cannot be resolved (`None`) is left out and said in `left_out`, never kept unresolved.
    ///
    /// # Errors
    /// [`ConfinementRefused`] from [`Self::check`], of the plan as given or as resolved.
    pub fn resolved_with(
        &self,
        resolve: &dyn Fn(&Path) -> Option<PathBuf>,
    ) -> Result<Self, ConfinementRefused> {
        self.check()?;
        let mut plan = self.clone();
        let mut gone = Vec::new();
        let mut each = |paths: &[PathBuf]| -> Vec<PathBuf> {
            paths
                .iter()
                .filter_map(|path| {
                    let real = resolve(path);
                    if real.is_none() {
                        gone.push(path.clone());
                    }
                    real
                })
                .collect()
        };
        plan.read = each(&self.read);
        plan.devices = each(&self.devices);
        plan.left_out.extend(gone);
        plan.check()?;
        Ok(plan)
    }
}
