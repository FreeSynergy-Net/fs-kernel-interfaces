//! The standard weather condition code.
//!
//! Pattern: Value Object - a code of a closed set FIXED BY A STANDARD (WMO code table 4677, `ww` 0 to 99); its text and its
//! icon are data looked up by name, never held here.

use fs_kernel_types::TypeProblem;

/// The highest present-weather code of WMO table 4677.
const WMO_LAST: u8 = 99;

/// Pattern: Value Object - one present-weather code of WMO table 4677 (0 to 99). A closed value because a standard fixes the
/// set (allowed by the data-not-code rule); the words and the freedesktop icon name of a code are data of the texts and icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WeatherCode {
    wmo: u8,
}

impl WeatherCode {
    /// The code `wmo` of table 4677.
    ///
    /// # Errors
    /// `OutOfRange`: above 99.
    pub fn from_wmo(wmo: u8) -> Result<Self, TypeProblem> {
        if wmo <= WMO_LAST {
            Ok(Self { wmo })
        } else {
            Err(TypeProblem::OutOfRange)
        }
    }

    /// The number of the table, for the outer edge only (wire, file).
    #[must_use]
    pub fn wmo(&self) -> u8 {
        self.wmo
    }
}
