//! Function sets: what every kind of record does, what a family of kinds shares (`data/function-sets.txt`).
//!
//! Pattern: Composite in a Registry – a set holds functions and includes other sets; the registry is filled from the data
//! file, a new set or function is a new line there and touches no code. Deviation: a set that states a word of a set it
//! includes replaces that function (the nearest statement wins), so "delete goes into the trash" is data too.
//!
//! A set says THAT a function exists and what it means (its word, what it does to the data, what takes it back). It never
//! says who may: rights, `human only` and the profile of a run stay where they are. The names of the sets are rows of
//! `capabilities.txt` under the topic `set.` ([`capability_of`]); nothing else lists them.

use std::collections::BTreeMap;
use std::fmt;

use crate::object::{Keyed, Registry};

/// The list as written in `data/function-sets.txt`, for programs that read the file themselves.
pub const SOURCE: &str = include_str!("../data/function-sets.txt");

/// The topic of the set names in `capabilities.txt` (`set.records`).
pub const CAPABILITY_TOPIC: &str = "set.";

/// The key of the ONE setting that says whether `delete` goes into the trash by default (user, 07.12.2026: "yes, but
/// you can change it in the settings"). The value lives in the settings module; switched off, `delete` is final and the
/// host asks first. It changes only what `delete` does: `restore` and `purge` stay functions of `records.trash`.
pub const SETTING_DELETE_INTO_TRASH: &str = "records.delete-into-trash";
/// The default of [`SETTING_DELETE_INTO_TRASH`]: into the trash.
pub const DELETE_INTO_TRASH_DEFAULT: bool = true;

/// The words the file may write for what a function does to the data; the same words as `"access"` in `commands.json`.
pub const ACCESS_WORDS: [&str; 3] = ["read", "write", "delete"];

/// The name of a set in `capabilities.txt` (`records.trash` gives `set.records.trash`).
#[must_use]
pub fn capability_of(set: &str) -> String {
    format!("{CAPABILITY_TOPIC}{set}")
}

/// Pattern: Value Object – one function of a set: a named place with a fixed meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Function {
    /// The word (`create`, `member.add`); the command key of a kind is `<kind>.<word>`.
    pub word: String,
    /// What it does to the data: one of [`ACCESS_WORDS`].
    pub access: String,
    /// The word of the function that takes it back (`delete` names `restore`); `None` = it cannot be taken back.
    pub reverts: Option<String>,
    /// The version of the set it came with.
    pub since: u32,
}

/// Pattern: Composite – one function set: its own functions and the sets it includes.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct FunctionSet {
    /// The name (`records`, `records.trash`).
    pub name: String,
    /// The version: a whole number, raised by every function that is added. No stage of trust.
    pub version: u32,
    /// Its own functions, in file order.
    pub functions: Vec<Function>,
    /// The sets it includes, by name.
    pub includes: Vec<String>,
}

impl Keyed for FunctionSet {
    fn key(&self) -> &str {
        &self.name
    }
}

/// One thing wrong in the file. The file is refused as a whole: nobody works with half a list.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Fault {
    /// The line in the file, counted from 1; `0` for a fault of the whole (a cycle, a missing set).
    pub line: usize,
    /// A fixed code (`function-sets-cycle`) for messages and tests.
    pub code: &'static str,
    /// What it is about (a set, a word).
    pub about: String,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (line {}): {}", self.code, self.line, self.about)
    }
}

/// Pattern: Registry – every function set by name, filled from data.
#[derive(Debug)]
pub struct FunctionSets {
    sets: Registry<FunctionSet>,
}

impl FunctionSets {
    /// The sets this version of the contract ships.
    ///
    /// # Panics
    /// Never for a released crate: the shipped file is read by the tests of the crate.
    #[must_use]
    pub fn shipped() -> Self {
        Self::read(SOURCE)
            .expect("the shipped function sets are checked by the tests of this crate")
    }

    /// Reads a file of the form of `data/function-sets.txt`.
    ///
    /// # Errors
    /// Every [`Fault`] found: a line of another form, a set without a head, a function newer than its set, an unknown
    /// access word, a word twice in one set, a word with two different access words in the file, a partner that is no function of the set as a kind sees it, an included set
    /// that does not exist, a set that includes itself by a way round.
    pub fn read(text: &str) -> Result<Self, Vec<Fault>> {
        let mut faults = Vec::new();
        let mut heads: BTreeMap<String, FunctionSet> = BTreeMap::new();
        let mut functions: Vec<(usize, String, Function)> = Vec::new();
        for (at, raw) in text.lines().enumerate() {
            let line = at + 1;
            let raw = raw.trim();
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = raw.split('|').map(str::trim).collect();
            let &[set, version, word, access, reverts, includes] = parts.as_slice() else {
                faults.push(fault(line, "function-sets-line", raw));
                continue;
            };
            let Ok(version) = version.parse::<u32>() else {
                faults.push(fault(line, "function-sets-line", raw));
                continue;
            };
            if set.is_empty() || version == 0 {
                faults.push(fault(line, "function-sets-line", raw));
            } else if word == "-" {
                let head = FunctionSet {
                    name: set.to_owned(),
                    version,
                    functions: Vec::new(),
                    includes: list(includes),
                };
                if heads.insert(set.to_owned(), head).is_some() {
                    faults.push(fault(line, "function-sets-set-twice", set));
                }
            } else if !ACCESS_WORDS.contains(&access) {
                faults.push(fault(line, "function-sets-access", access));
            } else {
                let function = Function {
                    word: word.to_owned(),
                    access: access.to_owned(),
                    reverts: (reverts != "-").then(|| reverts.to_owned()),
                    since: version,
                };
                functions.push((line, set.to_owned(), function));
            }
        }
        for (line, set, function) in functions {
            match heads.get_mut(&set) {
                None => faults.push(fault(line, "function-sets-no-head", &set)),
                Some(head) if function.since > head.version => {
                    faults.push(fault(line, "function-sets-newer-than-set", &function.word));
                }
                Some(head) if head.functions.iter().any(|f| f.word == function.word) => {
                    faults.push(fault(line, "function-sets-word-twice", &function.word));
                }
                Some(head) => head.functions.push(function),
            }
        }
        for head in heads.values() {
            for included in &head.includes {
                if !heads.contains_key(included) {
                    faults.push(fault(0, "function-sets-unknown-include", included));
                }
            }
        }
        if faults.is_empty() {
            for name in heads.keys() {
                if cycles(&heads, name, &mut Vec::new()) {
                    faults.push(fault(0, "function-sets-cycle", name));
                }
            }
        }
        let mut access: BTreeMap<&str, &str> = BTreeMap::new();
        for f in heads.values().flat_map(|s| s.functions.iter()) {
            if *access.entry(f.word.as_str()).or_insert(f.access.as_str()) != f.access {
                faults.push(fault(0, "function-sets-word-two-accesses", &f.word));
            }
        }
        drop(access);
        let mut sets = Registry::new();
        for head in heads.into_values() {
            // The map had one entry per name and no name is empty: the registry cannot refuse.
            let _ = sets.register(Box::new(head));
        }
        let all = Self { sets };
        if faults.is_empty() {
            for set in all.sets.iter() {
                let seen = all.functions_of(&set.name, set.version);
                for f in &seen {
                    if let Some(partner) = &f.reverts
                        && !seen.iter().any(|g| &g.word == partner)
                    {
                        faults.push(fault(0, "function-sets-partner", partner));
                    }
                }
            }
        }
        if faults.is_empty() {
            Ok(all)
        } else {
            Err(faults)
        }
    }

    /// The set under `name`.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&FunctionSet> {
        self.sets.get(name)
    }

    /// The names of all sets, in order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.sets.keys()
    }

    /// Every function a kind has that joined `name` at `version`: the set's own functions that came up to that version,
    /// and those of the sets it includes (at their current version), where a nearer statement of a word replaces a
    /// farther one. Empty for an unknown set. In order of the word.
    #[must_use]
    pub fn functions_of(&self, name: &str, version: u32) -> Vec<&Function> {
        let mut found: BTreeMap<&str, &Function> = BTreeMap::new();
        self.collect(name, Some(version), &mut found, &mut Vec::new());
        found.into_values().collect()
    }

    /// Whether `set` includes `other`, directly or by a way over other sets. A set does not include itself.
    #[must_use]
    pub fn includes(&self, set: &str, other: &str) -> bool {
        let mut way = Vec::new();
        self.reaches(set, other, &mut way)
    }

    fn reaches<'a>(&'a self, set: &str, other: &str, way: &mut Vec<&'a str>) -> bool {
        let Some(found) = self.sets.get(set) else {
            return false;
        };
        if way.contains(&found.name.as_str()) {
            return false;
        }
        way.push(&found.name);
        found
            .includes
            .iter()
            .any(|i| i == other || self.reaches(i, other, way))
    }

    /// Every function word any set knows, with what it does to the data (a word has ONE access in the whole file).
    #[must_use]
    pub fn words(&self) -> BTreeMap<&str, &str> {
        self.sets
            .iter()
            .flat_map(|s| s.functions.iter())
            .map(|f| (f.word.as_str(), f.access.as_str()))
            .collect()
    }

    fn collect<'a>(
        &'a self,
        name: &str,
        upto: Option<u32>,
        found: &mut BTreeMap<&'a str, &'a Function>,
        way: &mut Vec<&'a str>,
    ) {
        let Some(set) = self.sets.get(name) else {
            return;
        };
        if way.contains(&set.name.as_str()) {
            return;
        }
        way.push(&set.name);
        for f in &set.functions {
            if upto.is_none_or(|v| f.since <= v) {
                found.entry(f.word.as_str()).or_insert(f);
            }
        }
        for included in &set.includes {
            self.collect(included, None, found, way);
        }
        way.pop();
    }
}

fn fault(line: usize, code: &'static str, about: &str) -> Fault {
    Fault {
        line,
        code,
        about: about.to_owned(),
    }
}

fn list(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty() && *t != "-")
        .map(str::to_owned)
        .collect()
}

fn cycles<'a>(
    heads: &'a BTreeMap<String, FunctionSet>,
    name: &'a str,
    way: &mut Vec<&'a str>,
) -> bool {
    if way.contains(&name) {
        return true;
    }
    way.push(name);
    let hit = heads
        .get(name)
        .is_some_and(|s| s.includes.iter().any(|i| cycles(heads, i, way)));
    way.pop();
    hit
}
