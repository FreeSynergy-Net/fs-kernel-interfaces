//! Pattern: Registry – every function set by name, and the questions a reader asks it (which functions does a kind
//! have, which set states a word, does one set include another). Filled only by the reader (`read.rs`).

use std::collections::BTreeMap;

use super::{Function, FunctionSet};
use crate::object::Registry;

/// Pattern: Registry – every function set by name, filled from data.
#[derive(Debug)]
pub struct FunctionSets {
    pub(super) sets: Registry<FunctionSet>,
}

impl FunctionSets {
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
    /// and those of every set it includes, directly or over other sets (at their current version). Where two of these
    /// sets state the same word, the one that includes the other wins; a file where neither includes the other is
    /// refused at reading, so there is always one answer and the order of the lines never matters. Empty for an unknown
    /// set. In order of the word.
    #[must_use]
    pub fn functions_of(&self, name: &str, version: u32) -> Vec<&Function> {
        self.stated_of(name, version)
            .into_iter()
            .map(|(_, f)| f)
            .collect()
    }

    /// The same as [`FunctionSets::functions_of`], each function with the name of the set that states it.
    #[must_use]
    pub fn stated_of(&self, name: &str, version: u32) -> Vec<(&str, &Function)> {
        self.resolve(name, version)
            .map(|found| found.into_values().collect())
            .unwrap_or_default()
    }

    /// The winning statement per word, or the word two unrelated sets both state.
    pub(super) fn resolve(
        &self,
        name: &str,
        version: u32,
    ) -> Result<BTreeMap<&str, (&str, &Function)>, &str> {
        let mut reached = Vec::new();
        self.reach(name, &mut reached);
        let mut found: BTreeMap<&str, (&str, &Function)> = BTreeMap::new();
        for (at, set) in reached.iter().enumerate() {
            for f in &set.functions {
                if at == 0 && f.since > version {
                    continue;
                }
                match found.get(f.word.as_str()) {
                    Some((from, _)) if self.includes(from, &set.name) => {}
                    Some((from, _)) if !self.includes(&set.name, from) => return Err(&f.word),
                    _ => {
                        found.insert(&f.word, (&set.name, f));
                    }
                }
            }
        }
        Ok(found)
    }

    /// `name` first, then every set it includes, each once.
    fn reach<'a>(&'a self, name: &str, reached: &mut Vec<&'a FunctionSet>) {
        let Some(set) = self.sets.get(name) else {
            return;
        };
        if reached.iter().any(|r| r.name == set.name) {
            return;
        }
        reached.push(set);
        for included in &set.includes {
            self.reach(included, reached);
        }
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
}
