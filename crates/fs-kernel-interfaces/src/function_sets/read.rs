//! Pattern: Builder (one pass over the lines, then the checks of the whole) – reads `data/function-sets.txt` into the
//! registry. The file is taken whole or refused whole: nobody works with half a list.

use std::collections::BTreeMap;

use super::{ACCESS_WORDS, Fault, Function, FunctionSet, FunctionSets, SOURCE};
use crate::object::Registry;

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
    /// access word, a word twice in one set, a word with two different access words in the file, a word that two included sets state
    /// where neither includes the other, a partner that is no function of the set as a kind sees it, an included set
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
            faults = all.faults_of_the_whole();
        }
        if faults.is_empty() {
            Ok(all)
        } else {
            Err(faults)
        }
    }

    /// What only shows once every set is known: a word two unrelated sets state, a partner nobody offers.
    fn faults_of_the_whole(&self) -> Vec<Fault> {
        let mut faults = Vec::new();
        for set in self.sets.iter() {
            match self.resolve(&set.name, set.version) {
                Err(word) => faults.push(fault(
                    0,
                    "function-sets-word-ambiguous",
                    &format!("{}: {word}", set.name),
                )),
                Ok(seen) => {
                    for (_, f) in seen.values() {
                        if let Some(partner) = &f.reverts
                            && !seen.contains_key(partner.as_str())
                        {
                            faults.push(fault(0, "function-sets-partner", partner));
                        }
                    }
                }
            }
        }
        faults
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
