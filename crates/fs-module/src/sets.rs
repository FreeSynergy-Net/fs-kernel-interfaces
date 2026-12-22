//! What a kind of a module says about function sets in `catalog/commands.json` (`"kinds"`), and the rule that checks it.
//!
//! Pattern: Value Object (the declaration) + Specification (the check: one pure function over declarations and the data of
//! `fs_kernel_interfaces::function_sets`). Rule of the house: **offer or declare away, never silent** – for every set a kind joins,
//! each function is a declared command or is listed as absent with a reason. Null Object: the absent function is shown
//! locked with that reason, it is never just missing.
//!
//! The check says nothing about rights. A set states that a function exists; who may is the module's rules, as before.

use fs_kernel_interfaces::function_sets::FunctionSets;
use fs_kernel_interfaces::object::{CheckedName, CommandKey, KindKey, KindName};
use fs_kernel_types::{PartName, TypeProblem, ValueKindName};
use serde_json::Value;

use crate::commands_json::{CommandsJsonError, list_at, text_at};
use crate::declared::{Access, DeclaredCommand};
use crate::rules_json::{DeclaredRule, read_owned, read_rules};

/// A set a kind joined, at the version the module was written for.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct JoinedSet {
    /// The name of the set (`records`).
    pub name: String,
    /// Its version as the module knows it; functions that came later are not expected of this module.
    pub version: u32,
}

/// A function of a joined set that this kind does not offer, with the reason shown to people.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Absent {
    /// The function word (`search`).
    pub function: String,
    /// The word id (MF2) of the reason (`task.absent.search`).
    pub reason: String,
}

/// One kind of a module (`task`, `board`) and the function sets it joined.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DeclaredKind {
    /// The kind: the first part of its command keys (`task` for `task.create`).
    pub kind: KindKey,
    /// The sets it joined.
    pub sets: Vec<JoinedSet>,
    /// What it declares away.
    pub absent: Vec<Absent>,
    /// The type field of this kind that names its records (the `name` of `ActivityStreams` 2), as the type description
    /// spells it (`kinds[].names`). `None` = a record of this kind can be referred to but shows as unnamed. The owner
    /// says it; nobody guesses a name from another field. Checked by [`crate::check_kind_names`].
    pub names: Option<String>,
    /// The name of the type description of this kind's records (`Person`) - the SAME word as a command's `object` and a
    /// type field's `target` (`kinds[].object`). A reference with that `target` is answered by the owner of this kind.
    pub object: Option<KindName>,
    /// The reference fields whose records this kind OWNS: they go with it into the trash, back, and out (one unit).
    pub owned: Vec<PartName>,
    /// The record rules of its words.
    pub rules: Vec<DeclaredRule>,
}

impl DeclaredKind {
    /// A kind that joined nothing yet.
    #[must_use]
    pub fn new(kind: KindKey) -> Self {
        Self {
            kind,
            sets: Vec::new(),
            absent: Vec::new(),
            names: None,
            object: None,
            owned: Vec::new(),
            rules: Vec::new(),
        }
    }

    /// The same kind, joined to `set` at `version`.
    #[must_use]
    pub fn with_set(mut self, set: impl Into<String>, version: u32) -> Self {
        self.sets.push(JoinedSet {
            name: set.into(),
            version,
        });
        self
    }

    /// The same kind, whose records are named by the type field `field`.
    #[must_use]
    pub fn named_by(mut self, field: impl Into<String>) -> Self {
        self.names = Some(field.into());
        self
    }

    /// The same kind, whose records are of the type description `object`.
    #[must_use]
    pub fn for_object(mut self, object: KindName) -> Self {
        self.object = Some(object);
        self
    }

    /// The value kind of this kind's records: [`DeclaredKind::object`] as a name object. Always a whole (`Person`),
    /// never a basic word. `Ok(None)` = the kind declares no `object`. Whether the module ships a type description of
    /// that name is the kit row [`crate::check_kind_objects`].
    ///
    /// # Errors
    /// `object` is there and cannot name a whole: empty, too long, not `[A-Z][A-Za-z0-9]*` (so also a basic word).
    pub fn value_kind(&self) -> Result<Option<ValueKindName>, TypeProblem> {
        self.object.as_ref().map(ValueKindName::whole).transpose()
    }

    /// The same kind, with `function` declared away for `reason`.
    #[must_use]
    pub fn without(mut self, function: impl Into<String>, reason: impl Into<String>) -> Self {
        self.absent.push(Absent {
            function: function.into(),
            reason: reason.into(),
        });
        self
    }
}

/// Reads `"kinds"` of `commands.json`: `[{ "kind": "task", "sets": [{ "set": "records", "version": 1 }],
/// "absent": [{ "function": "search", "reason": "task.absent.search" }], "names": "title", "object": "Task" }]`. No
/// `kinds` = none (a module written before the sets). No `names` or `object` = `None`. Unknown fields are ignored.
///
/// # Errors
/// [`CommandsJsonError`] when the text is no JSON, `kinds`, `sets` or `absent` is no list, an entry has no `kind`, a set no
/// name or no whole version, an
/// absent entry no `function`, `names` or `object` is there and is no text (also `null`), `kind` is no kind key, or
/// `object` is no kind name. The refusal never repeats a refused text.
pub fn read_kinds(text: &str) -> Result<Vec<DeclaredKind>, CommandsJsonError> {
    let root: Value =
        serde_json::from_str(text).map_err(|e| CommandsJsonError::Json(e.to_string()))?;
    kinds_in(&root)
}

/// The kinds of an already parsed document, the ONE reader of a kind, shared by [`read_kinds`] and [`crate::read_sheet`].
pub(crate) fn kinds_in(root: &Value) -> Result<Vec<DeclaredKind>, CommandsJsonError> {
    let list = list_at(root, "kinds", "commands.json")?;
    let shape = |what: &str| CommandsJsonError::Shape(what.to_owned());
    let text_of = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    list.iter()
        .map(|k| {
            let word = text_of(k, "kind").ok_or_else(|| shape("a kind without `kind`"))?;
            let mut kind = DeclaredKind::new(
                KindKey::parse(&word).map_err(|_| shape("a `kind` that is no kind key"))?,
            );
            for s in list_at(k, "sets", kind.kind.as_str())? {
                let name = text_of(s, "set").ok_or_else(|| shape("a set without `set`"))?;
                let version = s
                    .get("version")
                    .and_then(Value::as_u64)
                    .and_then(|v| u32::try_from(v).ok())
                    .ok_or_else(|| shape("a set without a whole `version`"))?;
                kind.sets.push(JoinedSet { name, version });
            }
            for a in list_at(k, "absent", kind.kind.as_str())? {
                kind.absent.push(Absent {
                    function: text_of(a, "function")
                        .ok_or_else(|| shape("an absent entry without `function`"))?,
                    reason: text_of(a, "reason").unwrap_or_default(),
                });
            }
            kind.names = text_at(k, "names", kind.kind.as_str())?;
            kind.object = text_at(k, "object", kind.kind.as_str())?
                .map(|word| KindName::parse(&word))
                .transpose()
                .map_err(|_| shape(&format!("{}: `object` is no kind name", kind.kind)))?;
            kind.owned = read_owned(k, kind.kind.as_str())?;
            kind.rules = read_rules(k, kind.kind.as_str())?;
            Ok(kind)
        })
        .collect()
}

/// One breach of the rule, as a fixed code plus what it is about (`set-function-neither: task.search`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SetFault {
    /// The code.
    pub code: &'static str,
    /// The kind, set, or command key it is about.
    pub about: String,
}

impl std::fmt::Display for SetFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.about)
    }
}

/// Checks what the kinds of a module declare against the function sets. Empty = the module keeps the rule.
///
/// - `set-unknown`: a joined set that is not in the list; `set-version-unknown`: version 0 or newer than the list.
/// - `set-word-ambiguous`: two joined sets state the same word and neither includes the other (`records` and `values`
///   on one kind); nothing is ranked by the order in which the sets are named.
/// - `set-function-neither`: a function of a joined set that is neither a declared command nor declared away.
/// - `set-function-both`: declared AND declared away.
/// - `set-function-access`: the command does not state the access of the function.
/// - `set-function-revert`: the function has a partner that takes it back and the kind offers that partner, but the
///   command does not name it as its `revert`.
/// - `set-absent-unknown`: declared away, but no function of a joined set; `set-absent-no-reason`: without a reason.
/// - `set-word-other-access`: a command of the kind uses a function word of ANY set with another access (the quiet
///   re-invention: `x.delete` that only writes).
#[must_use]
pub fn check_sets(
    kinds: &[DeclaredKind],
    commands: &[DeclaredCommand],
    sets: &FunctionSets,
) -> Vec<SetFault> {
    let mut faults = Vec::new();
    let mut fail = |code: &'static str, about: String| faults.push(SetFault { code, about });
    let words = sets.words();
    for kind in kinds {
        // What a fault is about; it also names a word that makes no key.
        let key_of = |word: &str| format!("{}.{word}", kind.kind);
        let command_of = |word: &str| {
            let key = CommandKey::of(&kind.kind, word).ok()?;
            commands.iter().find(|c| c.key == key)
        };
        let is_absent = |word: &str| kind.absent.iter().any(|a| a.function == word);
        // The functions of the kind: per word the statement of the set that includes the other sets stating it.
        let mut functions: std::collections::BTreeMap<
            &str,
            (&str, &fs_kernel_interfaces::function_sets::Function),
        > = std::collections::BTreeMap::new();
        for joined in &kind.sets {
            let Some(set) = sets.get(&joined.name) else {
                fail("set-unknown", format!("{}: {}", kind.kind, joined.name));
                continue;
            };
            if joined.version == 0 || joined.version > set.version {
                fail(
                    "set-version-unknown",
                    format!("{}: {}", kind.kind, joined.name),
                );
                continue;
            }
            for (from, f) in sets.stated_of(&joined.name, joined.version) {
                match functions.get(f.word.as_str()) {
                    Some(&(had, _)) if had == from || sets.includes(had, from) => {}
                    Some(&(had, _)) if !sets.includes(from, had) => {
                        fail("set-word-ambiguous", key_of(&f.word));
                    }
                    _ => {
                        functions.insert(f.word.as_str(), (from, f));
                    }
                }
            }
        }
        for (word, (_, function)) in &functions {
            match (command_of(word), is_absent(word)) {
                (None, false) => fail("set-function-neither", key_of(word)),
                (Some(_), true) => fail("set-function-both", key_of(word)),
                (None, true) => {}
                (Some(command), false) => {
                    if command.access != Some(Access::from_word(&function.access)) {
                        fail("set-function-access", key_of(word));
                    }
                    if let Some(partner) = &function.reverts
                        && let Some(back) = command_of(partner)
                        && command.revert.as_ref() != Some(&back.key)
                    {
                        fail("set-function-revert", key_of(word));
                    }
                }
            }
        }
        for absent in &kind.absent {
            if !functions.contains_key(absent.function.as_str()) {
                fail("set-absent-unknown", key_of(&absent.function));
            } else if absent.reason.trim().is_empty() {
                fail("set-absent-no-reason", key_of(&absent.function));
            }
        }
        for command in commands {
            let Some(word) = command.key.word_of(&kind.kind) else {
                continue;
            };
            if functions.contains_key(word) {
                continue;
            }
            if let Some(access) = words.get(word)
                && command.access != Some(Access::from_word(access))
            {
                fail("set-word-other-access", command.key.to_string());
            }
        }
    }
    faults
}
