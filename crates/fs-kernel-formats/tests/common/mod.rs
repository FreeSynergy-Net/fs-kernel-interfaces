//! The sniffers the tests share: honest ones and ones that break a rule.
#![allow(dead_code)]

use fs_kernel_formats::registry::Keyed;
use fs_kernel_formats::{Candidate, Ending, Evidence, Sample, Sniffer};
use fs_kernel_types::MediaType;

pub fn media(text: &str) -> MediaType {
    MediaType::new(text).expect("a media type")
}

/// Knows PDF by its first bytes and claims nothing else.
pub struct Magic;

impl Keyed for Magic {
    fn key(&self) -> &'static str {
        "test-magic"
    }
}

impl Sniffer for Magic {
    fn sniff(&self, sample: &Sample<'_>) -> Vec<Candidate> {
        if sample.head().starts_with(b"%PDF-") {
            return vec![Candidate::new(
                media("application/pdf"),
                Evidence::Content,
                self.key(),
            )];
        }
        if sample.head().starts_with(b"MZ") {
            return vec![Candidate::new(
                media("application/vnd.microsoft.portable-executable"),
                Evidence::Content,
                self.key(),
            )];
        }
        Vec::new()
    }
}

/// Believes the claim and the ending.
pub struct Hearsay;

impl Keyed for Hearsay {
    fn key(&self) -> &'static str {
        "test-hearsay"
    }
}

impl Sniffer for Hearsay {
    fn sniff(&self, sample: &Sample<'_>) -> Vec<Candidate> {
        let mut found: Vec<Candidate> = sample
            .claim()
            .map(|c| Candidate::new(c.clone(), Evidence::Claim, self.key()))
            .into_iter()
            .collect();
        if sample
            .name()
            .is_some_and(|n| Ending::of_name(n).iter().any(|e| e.as_str() == "pdf"))
        {
            found.push(Candidate::new(
                media("application/pdf"),
                Evidence::Name,
                self.key(),
            ));
        }
        found
    }
}

/// Breaks the rule: turns a mere claim into content evidence.
pub struct Gullible;

impl Keyed for Gullible {
    fn key(&self) -> &'static str {
        "test-gullible"
    }
}

impl Sniffer for Gullible {
    fn sniff(&self, sample: &Sample<'_>) -> Vec<Candidate> {
        sample
            .claim()
            .map(|c| Candidate::new(c.clone(), Evidence::Content, self.key()))
            .into_iter()
            .collect()
    }
}

/// Says what the bytes prove and no more: plain words are `text/plain`, an archive is `application/zip`, a program is
/// a program. The name gives a name answer.
pub struct System;

impl Keyed for System {
    fn key(&self) -> &'static str {
        "test-system"
    }
}

impl Sniffer for System {
    fn sniff(&self, sample: &Sample<'_>) -> Vec<Candidate> {
        let mut found = Vec::new();
        let by_bytes = if sample.head().starts_with(b"MZ") {
            Some("application/vnd.microsoft.portable-executable")
        } else if sample.head().starts_with(b"PK\x03\x04") {
            Some("application/zip")
        } else if !sample.head().is_empty() && sample.head().is_ascii() {
            Some("text/plain")
        } else {
            None
        };
        found.extend(by_bytes.map(|t| Candidate::new(media(t), Evidence::Content, self.key())));
        let by_name = sample
            .name()
            .and_then(|n| match Ending::of_name(n).last()?.as_str() {
                "md" => Some("text/markdown"),
                "odt" => Some("application/vnd.oasis.opendocument.text"),
                "pdf" => Some("application/pdf"),
                _ => None,
            });
        found.extend(by_name.map(|t| Candidate::new(media(t), Evidence::Name, self.key())));
        found
    }
}

/// Breaks the rule: calls plain words Markdown because of the name, as content evidence.
pub struct Eager;

impl Keyed for Eager {
    fn key(&self) -> &'static str {
        "test-eager"
    }
}

impl Sniffer for Eager {
    fn sniff(&self, sample: &Sample<'_>) -> Vec<Candidate> {
        if sample
            .name()
            .is_some_and(|n| Ending::of_name(n).iter().any(|e| e.as_str() == "md"))
        {
            return vec![Candidate::new(
                media("text/markdown"),
                Evidence::Content,
                self.key(),
            )];
        }
        Vec::new()
    }
}
