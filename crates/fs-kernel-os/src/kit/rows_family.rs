//! The rows about families: K1, K2 and K3.
//!
//! Pattern: Conformance suite - one function per row; the broken rows come back as words, empty means conformant.

use crate::OsRefusal;

use crate::{FamilyName, FamilyRegistry, OsFamily, ProfileName};

use super::samples;

/// K1: the root answers every part away, has no package system, and fits no host.
#[must_use]
pub fn check_root(root: &dyn OsFamily) -> Vec<&'static str> {
    let mut broken = Vec::new();
    let said = |why: Option<&OsRefusal>| why.is_some_and(|w| !w.detail().is_empty());
    let all_away = [
        said(root.privilege().away()),
        said(root.places().away()),
        said(root.processes().away()),
        said(root.activity().away()),
        said(root.screen().away()),
    ];
    if !all_away.iter().all(|one| *one) {
        broken.push("K1 the root answers every part away, with a reason");
    }
    if !root.package_systems().is_empty() {
        broken.push("K1 the root has no package system");
    }
    if !root.parents().is_empty() {
        broken.push("K1 the root has no parent");
    }
    if samples().iter().any(|s| root.fits(&s.host).is_yes()) {
        broken.push("K1 the root fits no host");
    }
    broken
}

/// Pattern: Value Object - one golden row: for a family, WHICH family answers each security part (`None` = away).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecurityRow {
    /// The family the row is about.
    pub family: FamilyName,
    /// The family that answers `privilege`.
    pub privilege: Option<FamilyName>,
    /// The family that answers `processes`.
    pub processes: Option<FamilyName>,
    /// The family that answers `places`.
    pub places: Option<FamilyName>,
}

/// The family whose OWN object answers (the deepest parent that gives the same object), `None` when the part is away.
fn answering(
    family: &dyn OsFamily,
    address: &dyn Fn(&dyn OsFamily) -> Option<usize>,
) -> Option<FamilyName> {
    let mine = address(family)?;
    for parent in family.parents() {
        if address(parent.as_ref()) == Some(mine) {
            return answering(parent.as_ref(), address);
        }
    }
    Some(family.name().clone())
}

/// K2: which family answers `privilege`, `processes` and `places` equals `golden`, for every registered family; a family
/// without a row is red too. A change is red until the table is changed in a reviewed commit.
#[must_use]
pub fn check_security_table(
    registry: &FamilyRegistry,
    golden: &[SecurityRow],
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    for family in registry.families() {
        let actual = SecurityRow {
            family: family.name().clone(),
            privilege: answering(family.as_ref(), &|f| f.privilege().address()),
            processes: answering(family.as_ref(), &|f| f.processes().address()),
            places: answering(family.as_ref(), &|f| f.places().address()),
        };
        match golden.iter().find(|row| row.family == actual.family) {
            None => broken.push("K2 every family has a row in the security table"),
            Some(row) if *row != actual => {
                broken.push("K2 the family answers its security parts as the table says");
            }
            Some(_) => {}
        }
    }
    if golden.iter().any(|row| registry.get(&row.family).is_none()) {
        broken.push("K2 every row of the security table is a registered family");
    }
    broken
}

/// K3: over the host samples the registry picks what `expect` says (a sample not listed expects NO family); a tie or an
/// unknown profile family adds nothing (the host gets the family it fits without the profile, or none).
#[must_use]
pub fn check_one_family_per_host(
    registry: &FamilyRegistry,
    expect: &[(ProfileName, FamilyName)],
) -> Vec<&'static str> {
    let mut broken = Vec::new();
    for sample in samples() {
        let wanted = expect
            .iter()
            .find(|(name, _)| *name == sample.name)
            .map(|(_, f)| f);
        match (registry.pick(&sample.host), wanted) {
            (Ok(got), Some(want)) if got.name() == want => {}
            (Err(_), None) => {}
            (Ok(_), None) => broken.push("K3 a host with no family yet gets none"),
            (Ok(_), Some(_)) => broken.push("K3 the host gets the family the table names"),
            (Err(_), Some(_)) => broken.push("K3 the host gets exactly one family (no tie)"),
        }
    }
    broken
}
