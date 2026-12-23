//! The one-to-one map between our command keys and the names a provider's wire format allows.
//!
//! Pattern: Value Object (a checked bijection). Our keys have dots (`files.read`); a provider's names may not (`^[a-zA-Z0-9_-]{1,128}$`
//! at one provider). The adapter chooses the rule; this type refuses a collision (two keys, one wire name) when it is BUILT, never
//! overwrites. An unknown name in a reply resolves to nothing: the host answers `Refused` with the call id.

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{CheckedName, CommandKey};

use crate::codes::{LlmCode, keys};
use crate::names::WireToolName;

/// Pattern: Value Object - the checked map from command keys to wire names, for ONE ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolNames {
    pairs: Vec<(CommandKey, WireToolName)>,
}

/// A rule that replaces every character a strict provider refuses with `_` and cuts at 128 bytes. A default; the adapter may bring its own.
#[must_use]
pub fn default_wire_rule(key: &CommandKey) -> String {
    key.as_str()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(128)
        .collect()
}

impl ToolNames {
    /// The map of `keys` under `rule`.
    ///
    /// # Errors
    /// `tool-name-collision`: two keys (or one key twice) give the same wire name, or a wire name is not valid.
    pub fn build(
        keys_offered: &[CommandKey],
        rule: &dyn Fn(&CommandKey) -> String,
    ) -> Result<Self, Coded<LlmCode>> {
        let mut pairs: Vec<(CommandKey, WireToolName)> = Vec::new();
        for key in keys_offered {
            let collision =
                || Coded::new(LlmCode::ToolNameCollision).with_text(keys::VALUE, key.as_str());
            let wire = WireToolName::new(&rule(key)).map_err(|_| collision())?;
            if pairs.iter().any(|(k, w)| k == key || *w == wire) {
                return Err(collision());
            }
            pairs.push((key.clone(), wire));
        }
        Ok(Self { pairs })
    }

    /// The wire name of `key`.
    #[must_use]
    pub fn wire(&self, key: &CommandKey) -> Option<&WireToolName> {
        self.pairs.iter().find(|(k, _)| k == key).map(|(_, w)| w)
    }

    /// The key a wire name stands for; `None` = a name we never offered.
    #[must_use]
    pub fn resolve(&self, wire: &str) -> Option<&CommandKey> {
        self.pairs
            .iter()
            .find(|(_, w)| w.as_str() == wire)
            .map(|(k, _)| k)
    }

    /// The keys offered.
    pub fn keys(&self) -> impl Iterator<Item = &CommandKey> {
        self.pairs.iter().map(|(k, _)| k)
    }
}
