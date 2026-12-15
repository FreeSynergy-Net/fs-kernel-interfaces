//! The shape of the sample file, as text.
//!
//! Pattern: Adapter - the file's text shape, turned into objects once, at the edge (parse, don't validate).

use serde::Deserialize;

/// The whole file.
#[derive(Deserialize)]
pub(super) struct RawData {
    pub source: String,
    pub license: String,
    pub credit: String,
    pub issued: String,
    pub expires: String,
    pub horizon: String,
    pub coverage: RawCoverage,
    pub quantity: Vec<RawQuantity>,
    pub sample: Vec<RawSample>,
}

/// The covered area.
#[derive(Deserialize)]
pub(super) struct RawCoverage {
    pub south: String,
    pub west: String,
    pub north: String,
    pub east: String,
}

/// One quantity of the vocabulary.
#[derive(Deserialize)]
pub(super) struct RawQuantity {
    pub name: String,
    pub unit: String,
}

/// One sample.
#[derive(Deserialize)]
pub(super) struct RawSample {
    pub at: String,
    pub code: Option<u8>,
    #[serde(default)]
    pub readings: Vec<RawReading>,
}

/// One reading: the unit comes from the vocabulary.
#[derive(Deserialize)]
pub(super) struct RawReading {
    pub quantity: String,
    pub value: String,
}
