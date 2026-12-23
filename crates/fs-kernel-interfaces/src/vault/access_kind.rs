//! The kinds of vault access and the one parsed access.
//!
//! Pattern: Registry (a kind of the generic data-entry registry base) + Value Object - `person-field` and `runner` are objects
//! behind one trait, a new kind is a new entry. The spec TEXT is parsed once here, at the edge, into an [`AccessKind`].

use std::fmt;

use fs_kernel_registry::{Keyed, Registry};
use fs_kernel_types::CheckedName;
use fs_kernel_types::TypeProblem;
use fs_kernel_types::contract_name::ProviderName;

use super::{EntryKind, FieldName, VaultAction, VaultDenied, VaultSettings};

/// Pattern: Value Object - the NAME of an access kind as consent stores it: `runner:fs-module-broadcast` or
/// `field:fs-broadcast/stream-key`. Never a program path and never an interpreter.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccessName(String);

/// The longest access name, in bytes.
pub const ACCESS_NAME_MAX: usize = 256;

impl CheckedName for AccessName {
    fn parse(text: &str) -> Result<Self, TypeProblem> {
        let Some((prefix, rest)) = text.split_once(':') else {
            return Err(TypeProblem::Character);
        };
        if text.len() > ACCESS_NAME_MAX {
            return Err(TypeProblem::TooLong);
        }
        let named = match prefix {
            "runner" => ProviderName::parse(rest).is_ok(),
            "field" => rest.split_once('/').is_some_and(|(package, field)| {
                ProviderName::parse(package).is_ok() && FieldName::parse(field).is_ok()
            }),
            _ => false,
        };
        if named {
            Ok(Self(text.to_owned()))
        } else {
            Err(TypeProblem::Character)
        }
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AccessName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Pattern: Value Object - ONE introduced access: its kind key, the package (and field) it was introduced for, what its kind may do at all,
/// and the entry kinds the catalog lets it run with. Made from a spec only through [`AccessKinds::parse_spec`] or [`AccessKind::none`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessKind {
    key: String,
    name: Option<AccessName>,
    package: Option<ProviderName>,
    part: Option<FieldName>,
    powers: &'static [VaultAction],
    runs_with: Vec<EntryKind>,
}

impl AccessKind {
    /// Pattern: Null Object - no access at all (the root, an AI seat, a run): it may do nothing.
    #[must_use]
    pub fn none() -> Self {
        Self {
            key: "none".to_owned(),
            name: None,
            package: None,
            part: None,
            powers: &[],
            runs_with: Vec::new(),
        }
    }

    /// The key of the kind (`person-field`, `runner`, `none`).
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// The name consent stores; `None` for no access.
    #[must_use]
    pub fn name(&self) -> Option<&AccessName> {
        self.name.as_ref()
    }

    /// The package (a form's package, or the module of a runner).
    #[must_use]
    pub fn package(&self) -> Option<&ProviderName> {
        self.package.as_ref()
    }

    /// The form field of a person field.
    #[must_use]
    pub fn part(&self) -> Option<&FieldName> {
        self.part.as_ref()
    }

    /// Whether this kind may do `action` at all (before any entry is looked at).
    #[must_use]
    pub fn may(&self, action: VaultAction) -> bool {
        self.powers.contains(&action)
    }

    /// The entry kinds the module's catalog lets it run with (`runs_with`); empty until the vault resolves it.
    #[must_use]
    pub fn runs_with(&self) -> &[EntryKind] {
        &self.runs_with
    }

    /// The same access with the entry kinds the vault read from its own, signature-checked catalog (review VA-M5): never from the spec.
    #[must_use]
    pub fn resolved(mut self, runs_with: Vec<EntryKind>) -> Self {
        self.runs_with = runs_with;
        self
    }
}

/// Pattern: Registry entry - one kind of vault access: it turns the text of a spec into an [`AccessKind`] or refuses.
pub trait AccessKindDef: Keyed + Send + Sync {
    /// The access for `package` and `part` as the spec wrote them. Refuses text that is not of the form of this kind.
    ///
    /// # Errors
    /// `bad-input`: a name is not of its form, or a part is given or missing.
    fn make(&self, package: &str, part: &str) -> Result<AccessKind, VaultDenied>;
}

const FIELD_POWERS: &[VaultAction] = &[VaultAction::ShowOnce, VaultAction::Input];
const MANAGER_POWERS: &[VaultAction] = &[
    VaultAction::ShowOnce,
    VaultAction::Input,
    VaultAction::Generate,
    VaultAction::Rotate,
    VaultAction::Confirm,
    VaultAction::CancelRotate,
    VaultAction::Disable,
    VaultAction::Enable,
    VaultAction::Forget,
    VaultAction::Meta,
    VaultAction::List,
    VaultAction::Allow,
    VaultAction::ChangeWay,
];
const RUNNER_POWERS: &[VaultAction] = &[VaultAction::Lease, VaultAction::ClaimInput];

fn bad<T>(_: TypeProblem) -> Result<T, VaultDenied> {
    Err(VaultDenied::because(super::VaultReason::BadInput))
}

/// Pattern: Registry entry - `person-field`: the secret input field and the show-once display of a form. A field of the
/// management package may also manage entries and write consent; no field may lease.
#[derive(Clone, Debug)]
pub struct PersonFieldKind {
    management: ProviderName,
}

impl Keyed for PersonFieldKind {
    fn key(&self) -> &'static str {
        "person-field"
    }
}

impl AccessKindDef for PersonFieldKind {
    fn make(&self, package: &str, part: &str) -> Result<AccessKind, VaultDenied> {
        let (package, field) = match (ProviderName::parse(package), FieldName::parse(part)) {
            (Ok(p), Ok(f)) => (p, f),
            (Err(e), _) | (_, Err(e)) => return bad(e),
        };
        let name = AccessName::parse(&format!("field:{package}/{field}")).or_else(bad)?;
        let powers = if package == self.management {
            MANAGER_POWERS
        } else {
            FIELD_POWERS
        };
        Ok(AccessKind {
            key: self.key().to_owned(),
            name: Some(name),
            package: Some(package),
            part: Some(field),
            powers,
            runs_with: Vec::new(),
        })
    }
}

/// Pattern: Registry entry - `runner`: a module that uses a value in a handshake. It may lease and nothing else; it has no part.
#[derive(Clone, Copy, Debug, Default)]
pub struct RunnerKind;

impl Keyed for RunnerKind {
    fn key(&self) -> &'static str {
        "runner"
    }
}

impl AccessKindDef for RunnerKind {
    fn make(&self, package: &str, part: &str) -> Result<AccessKind, VaultDenied> {
        if !part.is_empty() {
            return Err(VaultDenied::because(super::VaultReason::BadInput));
        }
        let module = ProviderName::parse(package).or_else(bad)?;
        let name = AccessName::parse(&format!("runner:{module}")).or_else(bad)?;
        Ok(AccessKind {
            key: self.key().to_owned(),
            name: Some(name),
            package: Some(module),
            part: None,
            powers: RUNNER_POWERS,
            runs_with: Vec::new(),
        })
    }
}

/// Pattern: Registry - the kinds of vault access a spec may name. A new kind is one `register` call.
pub struct AccessKinds {
    kinds: Registry<dyn AccessKindDef>,
}

impl AccessKinds {
    /// `person-field` and `runner`, with the management package of `settings`.
    ///
    /// # Panics
    /// Never: the two keys are distinct.
    #[must_use]
    pub fn standard(settings: &VaultSettings) -> Self {
        let mut kinds: Registry<dyn AccessKindDef> = Registry::new();
        let person = PersonFieldKind {
            management: settings.management_package().clone(),
        };
        kinds.insert(Box::new(person)).expect("distinct keys");
        kinds.insert(Box::new(RunnerKind)).expect("distinct keys");
        Self { kinds }
    }

    /// The registry, to add a kind.
    pub fn kinds_mut(&mut self) -> &mut Registry<dyn AccessKindDef> {
        &mut self.kinds
    }

    /// Parse a spec ONCE, at the edge. An unknown kind is a refusal, not a guess (section 7a.7).
    ///
    /// # Errors
    /// `no-access`: the kind is not registered. `bad-input`: a name is not of the form of its kind.
    pub fn parse_spec(
        &self,
        kind: &str,
        package: &str,
        part: &str,
    ) -> Result<AccessKind, VaultDenied> {
        self.kinds
            .get(kind)
            .ok_or_else(VaultDenied::no_access)?
            .make(package, part)
    }
}
