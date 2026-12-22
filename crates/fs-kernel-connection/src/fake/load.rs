//! Reading the recorded data into objects.
//!
//! Pattern: Adapter - text in, objects out; every check happens here, once.

use std::collections::HashMap;
use std::net::IpAddr;
use std::time::Duration;

use fs_kernel_types::{BasicValue, MediaTypeName};

use super::DataProblem;
use super::raw::{RawData, RawEntry, RawPage};
use super::recorded::{Answer, RangeBehaviour, RecordedEntry, Reply};
use crate::{AttributionRef, ByteCap, Etag, HostList, LeaseRef, SourceRef, SourceSheet, TimeCap};

/// Everything the fake holds, as objects.
pub(super) struct Loaded {
    pub attribution: AttributionRef,
    pub dns: HashMap<String, Vec<IpAddr>>,
    pub entries: HashMap<SourceRef, RecordedEntry>,
    pub pages: HashMap<String, Reply>,
}

fn bad<T, E>(result: Result<T, E>) -> Result<T, DataProblem> {
    result.map_err(|_| DataProblem::BadValue)
}

pub(super) fn load(text: &str) -> Result<Loaded, DataProblem> {
    let raw: RawData = toml::from_str(text).map_err(|_| DataProblem::NotReadable)?;
    let mut dns = HashMap::new();
    for (host, addresses) in raw.dns {
        let ips = addresses
            .iter()
            .map(|a| bad(a.parse::<IpAddr>()))
            .collect::<Result<Vec<_>, _>>()?;
        dns.insert(host, ips);
    }
    let mut entries = HashMap::new();
    for e in &raw.entry {
        entries.insert(bad(SourceRef::parse(&e.name))?, entry(e)?);
    }
    let mut pages = HashMap::new();
    for p in &raw.page {
        pages.insert(p.url.clone(), reply(p)?);
    }
    Ok(Loaded {
        attribution: bad(AttributionRef::parse(&raw.attribution))?,
        dns,
        entries,
        pages,
    })
}

fn entry(raw: &RawEntry) -> Result<RecordedEntry, DataProblem> {
    let mut sheet = SourceSheet::new(
        bad(HostList::new(&raw.hosts))?,
        bad(ByteCap::new(raw.size_cap))?,
        bad(TimeCap::new(Duration::from_millis(raw.time_cap_ms)))?,
        Duration::from_secs(raw.expires_min_secs),
    );
    if let Some(lease) = &raw.credential {
        sheet = sheet.with_credential(bad(LeaseRef::parse(lease))?);
    }
    Ok(RecordedEntry {
        sheet,
        start: raw.start.clone(),
    })
}

fn reply(raw: &RawPage) -> Result<Reply, DataProblem> {
    if let Some(target) = &raw.redirect {
        return Ok(Reply::Redirect(target.clone()));
    }
    let body = match (&raw.body, raw.body_len) {
        (Some(text), _) => text.clone().into_bytes(),
        (None, Some(n)) => vec![b'x'; n],
        (None, None) => Vec::new(),
    };
    let media = bad(MediaTypeName::parse(
        raw.media.as_deref().unwrap_or("application/octet-stream"),
    ))?;
    let etag = match &raw.etag {
        Some(t) => Some(bad(Etag::parse(t))?),
        None => None,
    };
    Ok(Reply::Answer(Answer {
        body,
        media,
        expires: Duration::from_secs(raw.expires_secs.unwrap_or(0)),
        etag,
        took: Duration::from_millis(raw.took_ms.unwrap_or(0)),
        range: match raw.range.as_deref() {
            None | Some("honour") => RangeBehaviour::Honour,
            Some("ignore") => RangeBehaviour::Ignore,
            Some("short") => RangeBehaviour::Short,
            Some("mismatch") => RangeBehaviour::Mismatch,
            Some(_) => return Err(DataProblem::BadValue),
        },
    }))
}
