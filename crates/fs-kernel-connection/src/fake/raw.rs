//! The shape of the recorded data file.
//!
//! Pattern: Data Transfer Object - what serde reads; `load` turns it into objects, once.

use std::collections::HashMap;

use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct RawData {
    pub attribution: String,
    #[serde(default)]
    pub dns: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub entry: Vec<RawEntry>,
    #[serde(default)]
    pub page: Vec<RawPage>,
}

#[derive(Deserialize)]
pub(super) struct RawEntry {
    pub name: String,
    pub hosts: Vec<String>,
    pub start: String,
    pub size_cap: usize,
    pub time_cap_ms: u64,
    pub expires_min_secs: u64,
    pub credential: Option<String>,
}

#[derive(Deserialize)]
pub(super) struct RawPage {
    pub url: String,
    pub redirect: Option<String>,
    pub body: Option<String>,
    pub body_len: Option<usize>,
    pub media: Option<String>,
    pub expires_secs: Option<u64>,
    pub etag: Option<String>,
    pub took_ms: Option<u64>,
    pub range: Option<String>,
}
