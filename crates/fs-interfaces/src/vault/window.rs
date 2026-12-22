//! How old a stamp may be, and the defaults of the vault access.
//!
//! Pattern: Value Object over data - the defaults live in `data/vault-access.toml`; only a security ceiling is code.

use std::sync::OnceLock;
use std::time::Duration;

use fs_kernel_types::CheckedName;
use fs_kernel_types::contract_name::ProviderName;
use toml::Table;

/// The source of the defaults, for programs that read it themselves.
pub const VAULT_ACCESS_SOURCE: &str = include_str!("../../data/vault-access.toml");

/// Security floor in code: no profile may make the stamp window longer than this (stricter yes, weaker never).
const WINDOW_CEILING_SECONDS: u64 = 300;

/// Pattern: Value Object - how old a door-made stamp may be when the host answers a vault call. A kept stamp is no pass
/// (review R3). Made only through [`StampWindow::seconds`], which holds the ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StampWindow(Duration);

impl StampWindow {
    /// The window a profile asks for, held to 1 second at least and the ceiling at most.
    #[must_use]
    pub fn seconds(asked: u64) -> Self {
        Self(Duration::from_secs(asked.clamp(1, WINDOW_CEILING_SECONDS)))
    }

    /// The window as a duration.
    #[must_use]
    pub fn length(&self) -> Duration {
        self.0
    }
}

/// Pattern: State (a closed set) - what is wrong with a settings text; a caller matches on it, never on words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VaultSettingsProblem {
    /// The text is no TOML.
    NotToml,
    /// `management-package` is missing or not a provider name.
    ManagementPackage,
    /// `stamp-window-seconds` is missing or not a whole number of seconds.
    StampWindowSeconds,
}

impl std::fmt::Display for VaultSettingsProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotToml => "the vault settings are no TOML",
            Self::ManagementPackage => "management-package is missing or malformed",
            Self::StampWindowSeconds => "stamp-window-seconds is missing or malformed",
        })
    }
}

impl std::error::Error for VaultSettingsProblem {}

/// Pattern: Value Object - what the vault access reads from its defaults file: who may manage entries, and the stamp window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultSettings {
    management_package: ProviderName,
    window: StampWindow,
}

impl VaultSettings {
    /// The shipped defaults (read once).
    ///
    /// # Panics
    /// The shipped file is broken: that is a bug of this crate and its test fails first.
    #[must_use]
    pub fn standard() -> &'static Self {
        static STANDARD: OnceLock<VaultSettings> = OnceLock::new();
        STANDARD.get_or_init(|| {
            Self::read(VAULT_ACCESS_SOURCE).expect("data/vault-access.toml is well formed")
        })
    }

    /// Settings from TOML text.
    ///
    /// # Errors
    /// [`VaultSettingsProblem`]: the text is no TOML, or a word is missing or not of its form. It names the word, never a value.
    pub fn read(text: &str) -> Result<Self, VaultSettingsProblem> {
        let table: Table = text.parse().map_err(|_| VaultSettingsProblem::NotToml)?;
        let package = table
            .get("management-package")
            .and_then(toml::Value::as_str)
            .and_then(|p| ProviderName::parse(p).ok())
            .ok_or(VaultSettingsProblem::ManagementPackage)?;
        let seconds = table
            .get("stamp-window-seconds")
            .and_then(toml::Value::as_integer)
            .and_then(|s| u64::try_from(s).ok())
            .ok_or(VaultSettingsProblem::StampWindowSeconds)?;
        Ok(Self {
            management_package: package,
            window: StampWindow::seconds(seconds),
        })
    }

    /// The package whose person fields manage entries.
    #[must_use]
    pub fn management_package(&self) -> &ProviderName {
        &self.management_package
    }

    /// The stamp window.
    #[must_use]
    pub fn window(&self) -> StampWindow {
        self.window
    }
}
