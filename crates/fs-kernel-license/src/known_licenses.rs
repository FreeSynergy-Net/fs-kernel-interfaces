//! The table of known licenses, read from the data file that ships with this crate (card LC-2).
//!
//! Pattern: Repository - [`KnownLicenses`] is the table behind the port [`KnownPolicies`]; its rows are DATA
//! (`data/known-licenses.toml`, embedded at build time, so the table is released and signed with the crate; it is no
//! runtime setting and no field of any record). Pattern: Null Object on failure - a file that does not read (a syntax
//! error, an unknown or a missing column, a duplicate id) gives NO rows at all, never a partly filled table: every
//! license is then unknown and denied, and [`KnownLicenses::problem`] says why.

use std::collections::BTreeMap;

use fs_kernel_types::contract_name::CheckedName;

use crate::table_problem::{RowSource, TableProblem};
use crate::{KnownPolicies, LicenseKey, Operand, Permission, Policy, Purpose, Rule, Term};

/// The data file that ships with the crate.
const BUNDLED: &str = include_str!("../data/known-licenses.toml");

/// The columns every row states (all of them, in every row). Anything else is an unknown column.
const COLUMNS: &[&str] = &[
    "id",
    "source",
    "read_on",
    "reproduce",
    "distribute",
    "derive",
    "commercialize",
    "keep_private",
    "duties",
];

/// The closed vocabulary of duties a row may list, with the word of the rights vocabulary each stands for.
const DUTY_WORDS: &[(&str, &str)] = &[
    ("attribution", "odrl:attribute"),
    ("share-alike", "odrl:shareAlike"),
    ("notice-file", "fs:notice-file"),
    ("mark-changes", "fs:mark-changes"),
];

/// Pattern: Repository - the table of known licenses read from data. Either every row is there or none is.
#[derive(Clone, Debug, Default)]
pub struct KnownLicenses {
    rows: BTreeMap<LicenseKey, Policy>,
    sources: BTreeMap<LicenseKey, RowSource>,
    problem: Option<TableProblem>,
}

impl KnownLicenses {
    /// The table that ships with this crate. If its file does not read (it never should: a row of the kit checks it),
    /// the table is empty and [`problem`](Self::problem) names why; the caller writes one start line with it.
    ///
    /// There is no constructor from other text in a release build (`from_text` exists only with the feature `conformance`).
    #[must_use]
    pub fn bundled() -> Self {
        Self::of_text(BUNDLED)
    }

    /// A table read from `text` (the same format as the data file). Any problem gives an EMPTY table (nothing known,
    /// nothing allowed), never a partly filled one. Test equipment only (feature `conformance`): production code has ONE
    /// table, [`bundled`](Self::bundled), and never builds one from text at run time.
    #[cfg(feature = "conformance")]
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        Self::of_text(text)
    }

    fn of_text(text: &str) -> Self {
        match Self::read(text) {
            Ok(table) => table,
            Err(problem) => Self {
                rows: BTreeMap::new(),
                sources: BTreeMap::new(),
                problem: Some(problem),
            },
        }
    }

    /// Why the table is empty, if the file did not read.
    #[must_use]
    pub fn problem(&self) -> Option<&TableProblem> {
        self.problem.as_ref()
    }

    /// Where the row of `key` was read, and when.
    #[must_use]
    pub fn source_of(&self, key: &LicenseKey) -> Option<&RowSource> {
        self.sources.get(key)
    }

    /// How many licenses are known.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether no license is known (the floor).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    fn read(text: &str) -> Result<Self, TableProblem> {
        let root: toml::Table = text.parse().map_err(|_| TableProblem::Syntax)?;
        let list = root
            .get("license")
            .and_then(toml::Value::as_array)
            .filter(|rows| !rows.is_empty())
            .ok_or(TableProblem::NoRows)?;
        let mut table = Self::default();
        for (index, value) in list.iter().enumerate() {
            let row = index + 1;
            let columns = value.as_table().ok_or(TableProblem::WrongValue { row })?;
            if columns.keys().any(|k| !COLUMNS.contains(&k.as_str())) {
                return Err(TableProblem::UnknownColumn { row });
            }
            if COLUMNS.iter().any(|c| !columns.contains_key(*c)) {
                return Err(TableProblem::MissingColumn { row });
            }
            let words = |name: &str| -> Result<&str, TableProblem> {
                columns[name]
                    .as_str()
                    .ok_or(TableProblem::WrongValue { row })
            };
            let flag = |name: &str| -> Result<bool, TableProblem> {
                columns[name]
                    .as_bool()
                    .ok_or(TableProblem::WrongValue { row })
            };
            let key = LicenseKey::parse(words("id")?).map_err(|_| TableProblem::BadId { row })?;
            let source = words("source")?;
            let read_on = words("read_on")?;
            if !(source.starts_with("https://") || source.starts_with("own: ")) || !is_day(read_on)
            {
                return Err(TableProblem::BadSource { row });
            }
            let duties = duties_of(&columns["duties"]).ok_or(TableProblem::WrongValue { row })?;
            let (reproduce, keep_private) = (flag("reproduce")?, flag("keep_private")?);
            // A license that lets a copy be made lets it be kept private: a row that says otherwise is wrong.
            if reproduce && !keep_private {
                return Err(TableProblem::WrongValue { row });
            }
            let non_commercial = !flag("commercialize")?;
            let policy = policy_of(
                non_commercial,
                [
                    ("odrl:reproduce", reproduce),
                    ("odrl:distribute", flag("distribute")?),
                    ("odrl:derive", flag("derive")?),
                    ("odrl:commercialize", flag("commercialize")?),
                    ("fs:keep-private", keep_private),
                ],
                &duties,
            );
            if table.rows.insert(key.clone(), policy).is_some() {
                return Err(TableProblem::Duplicate { row });
            }
            table.sources.insert(
                key,
                RowSource {
                    source: source.to_owned(),
                    read_on: read_on.to_owned(),
                },
            );
        }
        Ok(table)
    }
}

/// `YYYY-MM-DD`, digits only (the kit does not need a calendar here: the day is a record of when, not a date to compute).
fn is_day(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                *b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
}

/// The policy of one row: a permission for every action that is a yes, each carrying every duty that is a yes.
fn policy_of<const A: usize>(
    non_commercial: bool,
    actions: [(&str, bool); A],
    duties: &[Term],
) -> Policy {
    let duty_words = duties;
    let permitted =
        actions
            .iter()
            .filter(|(_, yes)| *yes)
            .fold(Policy::nothing(), |policy, (word, _)| {
                // Keeping a private copy needs no attribution: the duties come with the other actions.
                let duties_here: &[Term] = if *word == "fs:keep-private" {
                    &[]
                } else {
                    duty_words
                };
                let permission = duties_here
                    .iter()
                    .fold(Permission::of(Rule::on(word_of(word))), |p, duty| {
                        p.with_duty(crate::Duty::of(duty.clone()))
                    });
                policy.permit(permission)
            });
    if !non_commercial {
        return permitted;
    }
    // A license for non-commercial use only: a commercial purpose is prohibited in every action; no purpose named is not-yet.
    let commercial = Purpose::any_of(
        Operand::parse("odrl:purpose").expect("a left operand"),
        vec![word_of("fs:commercial")],
    );
    ["odrl:reproduce", "odrl:distribute", "odrl:derive"]
        .iter()
        .fold(permitted, |policy, word| {
            policy.prohibit(Rule::on(word_of(word)).when(commercial.clone()))
        })
}

/// A word of the fixed vocabulary above.
fn word_of(word: &str) -> Term {
    Term::parse(word).expect("a word of the fixed vocabulary of the table")
}

impl KnownPolicies for KnownLicenses {
    fn policy(&self, key: &LicenseKey) -> Option<Policy> {
        self.rows.get(key).cloned()
    }
}

/// The duty words of a row: a list of words of [`DUTY_WORDS`], each once. Anything else is `None`.
fn duties_of(value: &toml::Value) -> Option<Vec<Term>> {
    let list = value.as_array()?;
    let mut seen: Vec<&str> = Vec::new();
    let mut words = Vec::new();
    for item in list {
        let name = item.as_str()?;
        let (_, word) = DUTY_WORDS.iter().find(|(n, _)| *n == name)?;
        if seen.contains(&name) {
            return None;
        }
        seen.push(name);
        words.push(word_of(word));
    }
    Some(words)
}
