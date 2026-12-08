//! The link mode as data: which part of a program is reached in which way.
//!
//! Pattern: Strategy in a [`Registry`] ([`Way`]) + Value Object ([`LinkPlan`]) - a way to reach a part (`linked` into the
//! process, its own `process` behind a socket, later others) is ONE object; the plan is a checked text of the program's
//! manifest that names, per part, the ways it accepts, best first. Deviation: the plan never makes anything itself and
//! knows no way: it only picks the first asked way the BUILD has registered.
//!
//! One notion for everything a program is made of: a module (part = its provider id) and a part that is no module, like
//! the 3D engine (part = `scene`), stand in the same value with the same words. What a way makes differs (`T`): a
//! [`Link`](super::Link) for a module, a frame source for the engine; the plan and the words do not.
//!
//! Rules:
//! 1. The plan is DATA of the program's manifest (value [`LINK_KEY`]), signed with the package. Nothing that runs
//!    changes it: no command, no profile, no run, no setting.
//! 2. The platform is not asked anywhere: a build registers the ways it has (everything in one process on iOS = only
//!    [`LINKED`]). A part none of whose asked ways is in the build is refused at the start ([`LinkPlan::open`]), never at
//!    the first command.
//! 3. A way never changes the meaning ([`dispatch`](super::Dispatch)): rights, record and report are equal on every way.
//!    A plan is therefore no security statement, and "linked" proves nothing about who sends (rule of [`Link`](super::Link)).
//! 4. No fallback after a failure: the way is picked by what the build HAS; if that way cannot open the part, that is
//!    the refusal. A second way is never tried silently.

use crate::module::kinds;
use std::collections::BTreeMap;

use crate::module::Refusal;

use super::{Keyed, Registry, Reply};

/// The key of the manifest value that carries the plan (one text, read by [`LinkPlan::read`]).
pub const LINK_KEY: &str = "fs:link";

/// The way "in this process": the part is linked into the program.
pub const LINKED: &str = "linked";

/// The way "its own process": the part is started and reached over a socket.
pub const PROCESS: &str = "process";

/// The part word that stands for every part the plan does not name.
pub const EVERY_PART: &str = "*";

/// The longest plan text, in bytes.
pub const PLAN_TEXT_MAX: usize = 4096;

/// The most parts a plan names (with [`EVERY_PART`]).
pub const PLAN_PARTS_MAX: usize = 64;

/// The most ways one part accepts.
pub const PLAN_WAYS_MAX: usize = 8;

/// Pattern: Strategy (one registered way) - ONE way to reach a part; its key is the word of the plan ([`LINKED`],
/// [`PROCESS`], a later one). `T` is what the caller holds afterwards (`dyn Link`, a frame source).
///
/// A build registers exactly the ways it can do; a new way is a new object and a new word, this file stays untouched.
///
/// Local on purpose (no `Send + Sync`): it answers with the local [`Reply`] and may hold what lives in the caller's `LocalSet`.
pub trait Way<T: ?Sized>: Keyed {
    /// Reach `part` in this way. The answer comes later ([`Reply`]): the way `process` starts a service and connects,
    /// and what fails there is known at the start, not at the first command.
    ///
    /// # Errors
    /// The way exists in the build and this part cannot be reached with it (not linked in, not installed, not
    /// started): the refusal of the way. The caller does not try another way ([`LinkPlan::open`]).
    fn open<'a>(&'a self, part: &'a str) -> Reply<'a, Box<T>>;
}

/// Pattern: Value Object (a checked text) - per part the ways it accepts, best first. Without a line for
/// [`EVERY_PART`] every part that is not named accepts [`PROCESS`] only; so does the plan of a manifest without the value
/// ([`LinkPlan::default`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkPlan {
    rest: Vec<String>,
    parts: BTreeMap<String, Vec<String>>,
}

impl Default for LinkPlan {
    fn default() -> Self {
        Self {
            rest: vec![PROCESS.into()],
            parts: BTreeMap::new(),
        }
    }
}

impl LinkPlan {
    /// The plan of the manifest text: entries `part=way[,way...]`, separated by white space, e.g.
    /// `*=process scene=linked,process net.freesynergy.person=linked`.
    ///
    /// # Errors
    /// `bad-arguments` 400: longer than [`PLAN_TEXT_MAX`], more than [`PLAN_PARTS_MAX`] entries, an entry without `=`,
    /// a part twice, an empty part or way, a way twice for one part, more than [`PLAN_WAYS_MAX`] ways, or a word with a
    /// character that is no word character (a part: ASCII letters, digits, `.`, `-`, `_`; a way: lower-case ASCII
    /// letters, digits, `-`). The plan is refused as a whole: the program does not start "as far as readable".
    #[allow(clippy::result_large_err)]
    pub fn read(text: &str) -> Result<Self, Refusal> {
        if text.len() > PLAN_TEXT_MAX {
            return Err(bad("is longer than a plan may be"));
        }
        let mut plan = Self::default();
        let mut named = 0;
        let mut rest_named = false;
        for entry in text.split_whitespace() {
            named += 1;
            if named > PLAN_PARTS_MAX {
                return Err(bad("names more parts than a plan may"));
            }
            let (part, ways) = entry
                .split_once('=')
                .ok_or_else(|| bad("has an entry without `=`"))?;
            let ways = ways_of_entry(ways)?;
            if part == EVERY_PART {
                if rest_named {
                    return Err(bad("names `*` twice"));
                }
                rest_named = true;
                plan.rest = ways;
            } else if !is_part(part) {
                return Err(bad("names a part that is no part word"));
            } else if plan.parts.insert(part.into(), ways).is_some() {
                return Err(bad("names a part twice"));
            }
        }
        Ok(plan)
    }

    /// The ways `part` accepts, best first: its own line, else the line of [`EVERY_PART`], else [`PROCESS`]. Never empty.
    #[must_use]
    pub fn ways_of(&self, part: &str) -> &[String] {
        self.parts.get(part).unwrap_or(&self.rest)
    }

    /// The way of `part` in a build that has `ways`: the first accepted way that is registered.
    ///
    /// # Errors
    /// `no-link-way` 501: the build has none of the ways the part accepts; the detail names the part.
    #[allow(clippy::result_large_err)]
    pub fn way_in<'a, T: ?Sized + 'static>(
        &self,
        part: &str,
        ways: &'a Registry<dyn Way<T>>,
    ) -> Result<&'a dyn Way<T>, Refusal> {
        self.ways_of(part)
            .iter()
            .find_map(|word| ways.get(word))
            .ok_or_else(|| Refusal::saying(&kinds::NO_LINK_WAY, part))
    }

    /// Reach `part`: by the first accepted way the build has ([`way_in`](Self::way_in)), and by no other.
    ///
    /// # Errors
    /// `no-link-way` 501 as [`way_in`](Self::way_in); else the refusal of the picked way (rule 4: no second try).
    pub fn open<'a, T: ?Sized + 'static>(
        &self,
        part: &'a str,
        ways: &'a Registry<dyn Way<T>>,
    ) -> Reply<'a, Box<T>> {
        match self.way_in(part, ways) {
            Ok(way) => way.open(part),
            Err(no) => Box::pin(async move { Err(no) }),
        }
    }

    /// The text [`read`](Self::read) reads back to this plan: the line of [`EVERY_PART`] first, then the parts, sorted.
    #[must_use]
    pub fn to_text(&self) -> String {
        std::iter::once((EVERY_PART, &self.rest))
            .chain(self.parts.iter().map(|(part, ways)| (part.as_str(), ways)))
            .map(|(part, ways)| format!("{part}={}", ways.join(",")))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// The ways of one entry, checked.
#[allow(clippy::result_large_err)]
fn ways_of_entry(text: &str) -> Result<Vec<String>, Refusal> {
    let mut ways: Vec<String> = Vec::new();
    for way in text.split(',') {
        if !is_way(way) {
            return Err(bad("names a way that is no way word"));
        }
        if ways.iter().any(|w| w == way) {
            return Err(bad("names a way twice for one part"));
        }
        if ways.len() == PLAN_WAYS_MAX {
            return Err(bad("names more ways for a part than a plan may"));
        }
        ways.push(way.into());
    }
    Ok(ways)
}

fn is_part(word: &str) -> bool {
    !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

fn is_way(word: &str) -> bool {
    !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// A plan that cannot stand. The text is never shown: it is manifest data of a package, the sentence is enough.
fn bad(why: &str) -> Refusal {
    Refusal::saying(&kinds::BAD_ARGUMENTS, &format!("link plan {why}"))
}
