//! What a module declares about its commands, as the checked value the wrapper asks before anything else.
//!
//! Pattern: Value Object (a checked set) - [`Declaration`] is built ONCE, at the start, from the module's installed
//! `catalog/commands.json` (`fs_module::declaration`); the traits only hand it over ([`ModuleRead::declared`]). The
//! declaration stays DATA: it is written by a person (`commands.toml`), never derived from the handlers, so
//! "declared = handled" ([`Declaration::handled_by`]) can fail.
//!
//! [`ModuleRead::declared`]: super::ModuleRead::declared

use std::collections::{BTreeMap, BTreeSet};

use fs_kernel_decision::Decide;

use super::{Context, HasAudience, Refusal, Sees};
use crate::function_sets::FunctionSets;
use crate::object::PROOFS_MAX;

/// The function set whose words a command may BE (`reads`): the wrapper answers exactly these through its read door.
pub const READ_SET: &str = "records.read";

/// How much of a key that is not declared a refusal shows. The ONE place a caller's key text is cut: nobody else
/// puts an undeclared key into a refusal, a log line or a trace.
pub const KEY_SHOWN_MAX: usize = 64;

/// Pattern: Value Object - what a wrapper must know about ONE declared command before it lets it through.
/// From outside the crate: [`CommandFacts::new`], then [`for_people_only`](CommandFacts::for_people_only),
/// [`reading`](CommandFacts::reading), [`seeing`](CommandFacts::seeing) and [`for_import`](CommandFacts::for_import).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CommandFacts {
    /// The contract key.
    pub key: String,
    /// The kind of object it is for (the name of its type description).
    pub kind: String,
    /// The AS2 activity type.
    pub activity: String,
    /// Only a person may send it; a bot is refused whatever its rights say.
    pub human_only: bool,
    /// The function word of the set `records.read` this command IS (`get`, `list`, `search`); such a command is
    /// answered by the wrapper through its own read door and never reaches `apply`.
    pub reads: Option<String>,
    /// The parameters that name an object the caller must be able to see ([`Sees`]). The wrapper redeems the proof of
    /// each one that has a value, as its LAST step before `apply`; a command that is refused earlier uses no proof up.
    pub sees: Vec<Sees>,
    /// A file that is imported may ask for this command (`import = true`): its word is an import word of the kind
    /// ([`Reading::checked`](crate::object::Reading::checked)). `false` = never from a file.
    pub import: bool,
}

impl CommandFacts {
    /// The command `key` for an object of `kind`, as AS2 `activity`; a bot may send it, it reaches `apply`.
    #[must_use]
    pub fn new(key: &str, kind: &str, activity: &str) -> Self {
        Self {
            key: key.into(),
            kind: kind.into(),
            activity: activity.into(),
            human_only: false,
            reads: None,
            sees: Vec::new(),
            import: false,
        }
    }

    /// The same command, only for a person.
    #[must_use]
    pub fn for_people_only(mut self) -> Self {
        self.human_only = true;
        self
    }

    /// The same command, as the function `word` of the set `records.read`.
    #[must_use]
    pub fn reading(mut self, word: &str) -> Self {
        self.reads = Some(word.into());
        self
    }

    /// The same command, whose parameter `param` names an object the caller must be able to see; the kind of that
    /// object stands in the parameter `kind_in`.
    #[must_use]
    pub fn seeing(mut self, param: &str, kind_in: &str) -> Self {
        self.sees.push(Sees::new(param, kind_in));
        self
    }

    /// The same command, which an imported file may ask for.
    #[must_use]
    pub fn for_import(mut self) -> Self {
        self.import = true;
        self
    }

    /// Why the `sees` facts of this command cannot be kept, if they cannot.
    fn sees_fault(&self) -> Option<&'static str> {
        let twice = |(i, s): (usize, &Sees)| self.sees[..i].iter().any(|t| t.param == s.param);
        if let Some(fault) = self.sees.iter().find_map(Sees::fault) {
            Some(fault)
        } else if self.sees.iter().enumerate().any(twice) {
            Some("declares `sees` twice for one parameter")
        } else if self
            .sees
            .iter()
            .any(|s| self.sees.iter().any(|t| t.param == s.kind_in))
        {
            Some("declares a `sees` parameter as the kind of another (an id is no kind word)")
        } else if self.sees.len() > PROOFS_MAX {
            Some("declares more `sees` parameters than a command carries proofs")
        } else if self.reads.is_some() && !self.sees.is_empty() {
            Some("is a read word and declares `sees` (a read never reaches `apply`)")
        } else {
            None
        }
    }
}

/// Pattern: Value Object (a checked set) - the declared commands of a module, by key. Built ONCE, at the start.
/// The empty declaration (`Default`) declares nothing: every command is `unknown-command`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declaration {
    commands: BTreeMap<String, CommandFacts>,
}

impl Declaration {
    /// The declaration of `commands`.
    ///
    /// # Errors
    /// `bad-arguments`: a key twice, an empty key, kind or activity, a `sees` that cannot be kept (an empty name, a
    /// parameter that names itself, one parameter twice, a `sees` parameter named as the kind of another, more than [`PROOFS_MAX`], or on a read word), a read word declared for import, or a read word that is not a function of the
    /// shipped set [`READ_SET`] (`lst` for `list`: the wrapper would have no read door for it, and the command would
    /// be neither a read nor handled). An incomplete declaration is refused as a whole: the module does not start,
    /// no command is served "as far as declared".
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn of(commands: Vec<CommandFacts>) -> Result<Self, Refusal> {
        let sets = FunctionSets::shipped();
        let read_words = sets.get(READ_SET).map(|s| s.functions.as_slice());
        let mut by_key = BTreeMap::new();
        for facts in commands {
            let empty = [
                ("key", &facts.key),
                ("kind", &facts.kind),
                ("activity", &facts.activity),
            ]
            .into_iter()
            .find(|(_, text)| text.trim().is_empty());
            if let Some((what, _)) = empty {
                return Err(incomplete(&facts.key, &format!("has an empty {what}")));
            }
            let known =
                |word: &String| read_words.is_some_and(|ws| ws.iter().any(|f| f.word == *word));
            if facts.reads.as_ref().is_some_and(|word| !known(word)) {
                return Err(incomplete(
                    &facts.key,
                    &format!("reads with a word that is not in `{READ_SET}`"),
                ));
            }
            if facts.import && facts.reads.is_some() {
                return Err(incomplete(
                    &facts.key,
                    "is a read word and declared for import",
                ));
            }
            if let Some(fault) = facts.sees_fault() {
                return Err(incomplete(&facts.key, fault));
            }
            let key = facts.key.clone();
            if by_key.insert(key.clone(), facts).is_some() {
                return Err(incomplete(&key, "is declared twice"));
            }
        }
        Ok(Self { commands: by_key })
    }

    /// The facts of `key`; `None` = not declared.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&CommandFacts> {
        self.commands.get(key)
    }

    /// All keys, sorted.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.commands.keys().map(String::as_str)
    }

    /// The first two questions of the wrapper, before the profile and the rules are asked: is `key` declared, and
    /// may THIS sender send it at all? `who` is the context of the seat, with the run the seat was started for.
    ///
    /// # Errors
    /// `unknown-command` 404: not declared (the detail shows at most [`KEY_SHOWN_MAX`] characters of the key, and
    /// only key characters). `forbidden` 403 (`human-only`): declared for people only and the sender is not a person
    /// at their own connection - a bot, a sort of actor that comes later, and ALSO a person's context that belongs to
    /// a run ([`Context::run`]): a workflow step is not the person, whoever started the workflow.
    #[allow(clippy::result_large_err)]
    pub fn admit(&self, key: &str, who: &Context) -> Result<&CommandFacts, Refusal> {
        let Some(facts) = self.commands.get(key) else {
            return Err(Refusal::of("unknown-command", 404, &shown(key)));
        };
        if facts.audience().decide(who).granted().is_none() {
            return Err(Refusal::forbidden("human-only"));
        }
        Ok(facts)
    }

    /// "Declared = handled": `handlers` are the keys a module has a handler for. Every declared command that is not
    /// a read word needs one, and no handler may stand for a key that is not declared (or that is a read word: the
    /// wrapper answers those itself). The wrapper asks this ONCE, when it is built.
    ///
    /// # Errors
    /// `bad-arguments`: the two sets differ; the detail names the first key that is only on one side. The module
    /// does not start.
    #[allow(clippy::result_large_err)]
    pub fn handled_by<'a>(
        &self,
        handlers: impl IntoIterator<Item = &'a str>,
    ) -> Result<(), Refusal> {
        let handled: BTreeSet<&str> = handlers.into_iter().collect();
        let wanted: BTreeSet<&str> = self
            .commands
            .values()
            .filter(|c| c.reads.is_none())
            .map(|c| c.key.as_str())
            .collect();
        if let Some(key) = wanted.difference(&handled).next() {
            return Err(incomplete(key, "is declared and has no handler"));
        }
        if let Some(key) = handled.difference(&wanted).next() {
            return Err(incomplete(key, "has a handler and is not declared for one"));
        }
        Ok(())
    }
}

/// A declaration that cannot stand; `key` is the module's own text, so it is shown as written.
fn incomplete(key: &str, why: &str) -> Refusal {
    Refusal::of("bad-arguments", 400, &format!("command `{key}` {why}"))
}

/// What a refusal shows of a key nobody declared: its key characters, cut at [`KEY_SHOWN_MAX`].
fn shown(key: &str) -> String {
    key.chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .take(KEY_SHOWN_MAX)
        .collect()
}
