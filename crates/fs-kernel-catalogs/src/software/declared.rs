//! Pattern: Value object – what a package says about the kinds it brings (by `KindName`, the name of the type description) and the modules' kinds it works with, carried
//! unchanged by the catalog (the same way as [`FormatSpec`](fs_kernel_formats::FormatSpec)). The catalog states only what
//! a package CLAIMS; a module that reads it (for example the vault) narrows with it, never widens.

use fs_kernel_types::{BasicType, FieldDescription, KindName, ProviderName};

/// The fields of one kind the package brings, as its own description declares them (the one `FieldDescription`, not a
/// second shape of it).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeclaredKind {
    /// The kind the fields belong to.
    pub kind: KindName,
    /// Its fields, in the order of the declaration.
    pub fields: Vec<FieldDescription>,
}

impl DeclaredKind {
    /// A kind with its fields.
    #[must_use]
    pub fn new(kind: KindName, fields: Vec<FieldDescription>) -> Self {
        Self { kind, fields }
    }
}

/// The kinds of another module's data the package works with (`fs:uses`), for example the kinds of entries it runs
/// with in the vault.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Uses {
    /// The module whose kinds these are.
    pub module: ProviderName,
    /// The kinds of that module.
    pub kinds: Vec<KindName>,
}

impl Uses {
    /// What a package uses of one module.
    #[must_use]
    pub fn new(module: ProviderName, kinds: Vec<KindName>) -> Self {
        Self { module, kinds }
    }
}

/// The declared parts of an offer. A part that is empty means "not declared", never "none exist".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Declared {
    /// The kinds the package brings, with their fields.
    pub kinds: Vec<DeclaredKind>,
    /// What the package uses of other modules.
    pub uses: Vec<Uses>,
}

impl Declared {
    /// Every field of the declared kinds whose basic type is `basic`, with its kind.
    #[must_use]
    pub fn fields_with(&self, basic: BasicType) -> Vec<(&KindName, &FieldDescription)> {
        self.kinds
            .iter()
            .flat_map(|k| k.fields.iter().map(move |f| (&k.kind, f)))
            .filter(|(_, f)| f.basic == basic)
            .collect()
    }

    /// The kinds of `module` the package says it uses (empty: not declared).
    #[must_use]
    pub fn kinds_used_of(&self, module: &ProviderName) -> Vec<&KindName> {
        self.uses
            .iter()
            .filter(|u| &u.module == module)
            .flat_map(|u| u.kinds.iter())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_kernel_types::CheckedName;

    fn kind(text: &str) -> KindName {
        KindName::parse(text).unwrap()
    }

    #[test]
    fn fields_with_a_basic_type_are_found_and_nothing_is_none() {
        let mut declared = Declared::default();
        assert_eq!(declared.fields_with(BasicType::Text).len(), 0);
        declared.kinds.push(DeclaredKind::new(
            kind("Mail"),
            vec![FieldDescription::new("password", BasicType::Text)],
        ));
        let found = declared.fields_with(BasicType::Text);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1.name, "password");
        assert_eq!(declared.fields_with(BasicType::Email).len(), 0);
    }

    #[test]
    fn the_kinds_used_of_one_module_are_told_by_the_offer() {
        let vault = ProviderName::parse("vault").unwrap();
        let other = ProviderName::parse("person").unwrap();
        let mut declared = Declared::default();
        assert_eq!(declared.kinds_used_of(&vault).len(), 0);
        declared
            .uses
            .push(Uses::new(vault.clone(), vec![kind("Mail")]));
        assert_eq!(declared.kinds_used_of(&vault), vec![&kind("Mail")]);
        assert_eq!(declared.kinds_used_of(&other).len(), 0);
    }
}
