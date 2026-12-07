//! The decision behind [`OPEN_ASK`](super::OPEN_ASK): from what was found out and the two lists of offers to one answer.
//!
//! Pattern: Specification (every declaration is asked [`Declared::answers`]) + Strategy ([`Here`]: what only this
//! machine and its person know). Pure: no I/O, no clock, no state.

use fs_kernel_formats::{Declared, FormatSpec, KindKey};

use crate::software::Offer;

use super::{Answer, Asked, Known, Load, Opener, Reason, Want};

/// Pattern: Strategy - the facts only this installation knows. The host implements it once.
pub trait Here {
    /// Whether a file of the offer exists for this machine (target, system).
    fn fits(&self, offer: &Offer) -> bool;
    /// Whether this machine can seal the process of the offer's package. Answer `false` when in doubt: a package that
    /// is not sealed is never reported as sealed.
    fn sealed(&self, offer: &Offer) -> bool;
    /// Whether this installation writes this closed format (the catalog's policy, data the person can change).
    fn writes_closed(&self, format: &FormatSpec) -> bool;
}

/// The offers of the sources the person has entered, and how many sources could not be asked.
#[derive(Debug, Clone, Copy)]
pub struct Sources<'a> {
    /// Every offer of every source that answered.
    pub offers: &'a [Offer],
    /// Sources that could not be asked (offline, refused, stale beyond their floor). More than none turns a "nobody"
    /// into "could not ask".
    pub unasked: usize,
}

/// How one offer stands to the question.
struct Match {
    shapes: Vec<KindKey>,
    /// It would answer, but only by writing a closed format this installation does not write.
    closed_only: bool,
}

fn matching(offer: &Offer, asked: &Asked, here: &dyn Here) -> Option<Match> {
    let mut shapes = Vec::new();
    let mut closed = false;
    for format in offer.formats.iter().filter(|f| f.answers(&asked.finding)) {
        match asked.want {
            Want::Read if format.reads => shapes.extend(format.shapes.iter().cloned()),
            Want::Write if format.writes => {
                if format.open.is_open() || here.writes_closed(format) {
                    shapes.extend(format.shapes.iter().cloned());
                } else {
                    closed = true;
                }
            }
            _ => {}
        }
    }
    for service in offer.services.iter().filter(|s| s.answers(&asked.finding)) {
        let does = match asked.want {
            Want::Read => service.reads,
            Want::Write => service.writes,
        };
        if does {
            shapes.extend(service.shapes.iter().cloned());
        }
    }
    shapes.sort();
    shapes.dedup();
    if shapes.is_empty() && !closed {
        return None;
    }
    Some(Match {
        closed_only: shapes.is_empty(),
        shapes,
    })
}

/// The answer. Order of the rules, each stated once:
/// 1. an installed offer handles it → [`Answer::Opens`] (one opener per package and kind), with what was found out -
///    a name the bytes contradict is told also when something opens;
/// 2. else an offer of a source handles it and fits this machine → [`Answer::Loadable`] with exactly those packages;
/// 3. else [`Answer::Nobody`], with the FIRST reason that holds: nothing says what it is → `unknown-type`; a source
///    could not be asked → `could-not-ask` (before every "nobody has it"); a package exists but for another machine →
///    `not-for-this-machine`; only the writing of a closed format stood in the way → `closed-write`; else `no-package`.
#[must_use]
pub fn answer(asked: &Asked, installed: &[Offer], sources: Sources<'_>, here: &dyn Here) -> Answer {
    let specs = installed
        .iter()
        .chain(sources.offers)
        .flat_map(|o| o.formats.iter());
    let known = Known {
        finding: asked.finding.clone(),
        disagrees: asked.finding.disagrees(specs),
        raw: None,
    };

    let mut closed = false;
    let mut with = Vec::new();
    for offer in installed {
        let Some(found) = matching(offer, asked, here) else {
            continue;
        };
        closed |= found.closed_only;
        with.extend(found.shapes.into_iter().map(|shape| Opener {
            package: offer.name.clone(),
            shape,
            runs_unsealed: !here.sealed(offer),
        }));
    }
    if !with.is_empty() {
        return Answer::Opens { with, known };
    }

    let mut packages = Vec::new();
    let mut elsewhere = false;
    for offer in sources.offers {
        let Some(found) = matching(offer, asked, here) else {
            continue;
        };
        if found.closed_only {
            closed = true;
        } else if here.fits(offer) {
            // the same package in two sources is named once; the WORSE word about sealing wins, whatever the order
            let unsealed = !here.sealed(offer);
            match packages
                .iter_mut()
                .find(|l: &&mut Load| l.package == offer.name)
            {
                Some(load) => load.runs_unsealed |= unsealed,
                None => packages.push(Load {
                    package: offer.name.clone(),
                    runs_unsealed: unsealed,
                }),
            }
        } else {
            elsewhere = true;
        }
    }
    if !packages.is_empty() {
        return Answer::Loadable { packages, known };
    }

    let nothing_found = asked.finding.candidates.is_empty() && asked.finding.host.is_none();
    let key = if nothing_found {
        Reason::UNKNOWN_TYPE
    } else if sources.unasked > 0 {
        Reason::COULD_NOT_ASK
    } else if elsewhere {
        Reason::NOT_FOR_THIS_MACHINE
    } else if closed {
        Reason::CLOSED_WRITE
    } else {
        Reason::NO_PACKAGE
    };
    Answer::Nobody {
        reason: Reason::new(key),
        known,
    }
}
