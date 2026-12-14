//! Whether an export license is accepted.
//!
//! Pattern: Specification (policy containment) - a chosen license is accepted only if it is never looser than a source.

use fs_kernel_decision::{Pending, Ruling};

use crate::{Accepted, License, Looser};

impl License {
    /// May `chosen` be the license of an export of data from all of `sources`? Yes only if `chosen` grants nothing a source
    /// does not grant (or prohibits) and drops no duty a source requires; no, with where it is looser; not-yet when an
    /// `OR` has no recorded choice or two constraints cannot be compared - never a yes then. Personal overrides do not
    /// count unless their claim says they may be passed on. No source: no say.
    pub fn accepts_export(sources: &[Self], chosen: &Self) -> Ruling<Accepted, Looser> {
        if sources.is_empty() {
            return Ruling::Nothing;
        }
        let mine = match chosen.export_policy() {
            Ok(policy) => policy,
            Err(pending) => return Ruling::NotYet(pending),
        };
        let mut waiting: Option<Pending> = None;
        for source in sources {
            let theirs = match source.export_policy() {
                Ok(policy) => policy,
                Err(pending) => {
                    waiting = Some(waiting.take().map_or(pending.clone(), |w| w.and(pending)));
                    continue;
                }
            };
            match mine.no_looser_than(&theirs) {
                Ruling::No(excess) => return Ruling::No(Looser::than(source.basis(), excess)),
                Ruling::NotYet(pending) => {
                    waiting = Some(waiting.take().map_or(pending.clone(), |w| w.and(pending)));
                }
                Ruling::Yes(()) | Ruling::Nothing => {}
            }
        }
        match waiting {
            Some(pending) => Ruling::NotYet(pending),
            None => Ruling::Yes(Accepted::against(sources.iter().map(Self::basis).collect())),
        }
    }
}
