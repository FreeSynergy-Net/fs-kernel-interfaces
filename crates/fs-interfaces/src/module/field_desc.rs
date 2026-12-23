//! `FieldDesc`: one field of a [`FormEntry`](super::FormEntry): its basic type and, for a `measure`, the declared dimension.
//!
//! Pattern: Value Object (parse once at the edge, [`RawField`] -> [`FieldDesc`]) - the dimension is valid only on `measure`; the unit is
//! no part of the description (each value carries its own).

use fs_kernel_types::DimensionName;
use fs_kernel_types::contract_name::CheckedName;

use super::form_entry::FormEntryProblem;
use super::form_word::FieldBasic;

/// A field as text, at the edge: name, basic word and the dimension (`None` = none given, a free unit).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawField {
    /// The field name.
    pub name: String,
    /// The basic word (`text`, `measure` ...).
    pub basic: String,
    /// The dimension word; only valid with the basic `measure`.
    pub dimension: Option<String>,
}

impl RawField {
    /// A field without a dimension.
    #[must_use]
    pub fn new(name: &str, basic: &str) -> Self {
        Self {
            name: name.to_owned(),
            basic: basic.to_owned(),
            dimension: None,
        }
    }

    /// The same field with a dimension (valid only on `measure`).
    #[must_use]
    pub fn with_dimension(mut self, dimension: &str) -> Self {
        self.dimension = Some(dimension.to_owned());
        self
    }
}

/// Pattern: Value Object - the basic type of a field and, only for `measure`, the dimension its unit belongs to (`None` = a free unit).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDesc {
    basic: FieldBasic,
    dimension: Option<DimensionName>,
}

impl FieldDesc {
    /// Checks the basic word and the dimension of `raw` once.
    ///
    /// # Errors
    /// `form-entry-unknown-field-word`; `form-entry-dimension-not-measure` (a dimension on another basic than `measure`);
    /// `form-entry-bad-dimension` (not a dimension name).
    pub fn parse(raw: &RawField) -> Result<Self, FormEntryProblem> {
        let basic = FieldBasic::from_word(&raw.basic)
            .ok_or_else(|| FormEntryProblem::new("form-entry-unknown-field-word", &raw.basic))?;
        let dimension = match &raw.dimension {
            None => None,
            Some(text) if basic != FieldBasic::Measure => {
                return Err(FormEntryProblem::new(
                    "form-entry-dimension-not-measure",
                    text,
                ));
            }
            Some(text) => Some(
                DimensionName::parse(text)
                    .map_err(|_| FormEntryProblem::new("form-entry-bad-dimension", text))?,
            ),
        };
        Ok(Self { basic, dimension })
    }

    /// The basic type.
    #[must_use]
    pub fn basic(&self) -> FieldBasic {
        self.basic
    }

    /// The declared dimension of a `measure`; `None` = a free unit (and always `None` for another basic).
    #[must_use]
    pub fn dimension(&self) -> Option<&DimensionName> {
        self.dimension.as_ref()
    }

    pub(super) fn to_raw(&self, name: String) -> RawField {
        RawField {
            name,
            basic: self.basic.word().to_owned(),
            dimension: self.dimension.as_ref().map(ToString::to_string),
        }
    }
}
