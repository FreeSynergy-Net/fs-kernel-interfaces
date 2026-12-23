//! A [`ConditionSpec`] as flat name/text pairs: the ONE form for command arguments and for typed table rows.
//!
//! Pattern: Composite written as a path list (Materialized Path) - a command carries only `path = text` pairs
//! ([`Value`]) and a typed table only rows, so the tree is said by the names: below a prefix,
//! `kind` is the kind of a node, `arg.<name>` one of its arguments, `<n>.` (from 1, no gap) its n-th part.
//!
//! ```text
//! condition.kind           = all
//! condition.1.kind         = answer.equals
//! condition.1.arg.question = q2
//! condition.1.arg.value    = red
//! condition.2.kind         = not
//! condition.2.1.kind       = answer.answered
//! condition.2.1.arg.question = q3
//! ```
//!
//! A module stores exactly these pairs (one row per pair: owner, path, text - with the empty prefix) and takes
//! exactly these pairs in a command (`logic.set`, the `where` of a profile, `admits`): no module has a form of its own.
//! The capnp form (`Common.ConditionSpec`) stays for the contracts that carry a tree as a struct (`page` with `where`).
//!
//! What is read here is still only a DESCRIPTION: it goes through [`ConditionSpec::about`] and a maker like any other.

use crate::module::kinds;
use std::collections::BTreeMap;

use crate::module::{Refusal, Value};

use super::{ABOUT, ConditionSpec};

/// The deepest tree the flat form carries (the root is depth 1).
pub const SPEC_DEPTH_MAX: usize = 8;
/// The most nodes of one tree in the flat form.
pub const SPEC_NODES_MAX: usize = 64;
/// The most arguments of ONE node.
pub const SPEC_ARGS_MAX: usize = 16;
/// The longest kind, argument name or argument text, in bytes. These four are the ONE set of borders of a condition: the
/// flat form, a `where` of the wire and the reader of the wire all use them. This is the ONE place that bounds a
/// single text of a stored condition; a transport may bound a whole command, never less than this.
pub const SPEC_TEXT_MAX: usize = 1024;

const KIND: &str = "kind";
const ARG: &str = "arg.";

#[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
impl ConditionSpec {
    /// Whether this tree is within the four borders ([`SPEC_DEPTH_MAX`], [`SPEC_NODES_MAX`], [`SPEC_ARGS_MAX`],
    /// [`SPEC_TEXT_MAX`]). Size only: it says nothing about names, kinds or facts. It stops at the first breach.
    #[must_use]
    pub fn within_borders(&self) -> bool {
        self.fits(1, &mut 0)
    }

    fn fits(&self, depth: usize, nodes: &mut usize) -> bool {
        *nodes += 1;
        depth <= SPEC_DEPTH_MAX
            && *nodes <= SPEC_NODES_MAX
            && self.args.len() <= SPEC_ARGS_MAX
            && !long(&self.kind)
            && !self.args.iter().any(|a| long(&a.path) || long(&a.text))
            && self.parts.iter().all(|p| p.fits(depth + 1, nodes))
    }

    /// This description as pairs below `prefix` (`condition` gives `condition.kind` ...; the empty prefix gives
    /// `kind` ...: the rows of a table). The order is fixed: a node's kind, its arguments as written, its parts.
    ///
    /// # Errors
    /// `bad-arguments`: what [`ConditionSpec::from_args`] would refuse - an empty kind or argument name, an argument
    /// twice or named `about.…`, deeper than [`SPEC_DEPTH_MAX`], more nodes than [`SPEC_NODES_MAX`], more arguments
    /// on a node than [`SPEC_ARGS_MAX`], a kind, name or text longer than [`SPEC_TEXT_MAX`]. So whatever was written
    /// can be read again, and is the same description.
    pub fn to_args(&self, prefix: &str) -> Result<Vec<Value>, Refusal> {
        let mut out = Vec::new();
        let mut nodes = 0;
        self.write(&at(prefix), 1, &mut nodes, &mut out)?;
        Ok(out)
    }

    fn write(
        &self,
        at: &str,
        depth: usize,
        nodes: &mut usize,
        out: &mut Vec<Value>,
    ) -> Result<(), Refusal> {
        *nodes += 1;
        if depth > SPEC_DEPTH_MAX || *nodes > SPEC_NODES_MAX {
            return Err(bad("the condition is too deep or too large"));
        }
        check_node(&self.kind, &self.args)?;
        out.push(Value::new(&format!("{at}{KIND}"), &self.kind));
        for a in &self.args {
            out.push(Value::new(&format!("{at}{ARG}{}", a.path), &a.text));
        }
        for (i, part) in self.parts.iter().enumerate() {
            part.write(&format!("{at}{}.", i + 1), depth + 1, nodes, out)?;
        }
        Ok(())
    }

    /// The description the pairs below `prefix` say; pairs of other names are not looked at (they are the other
    /// arguments of the command). `None` = no pair below `prefix`: no condition was given.
    /// The pairs may come in any order: the parts are placed by their number. The arguments of a node keep the order
    /// the pairs came in, and that order carries NO meaning: an argument is read by its name, table rows promise no
    /// order, and two descriptions that differ only in the order of a node's arguments say the same.
    ///
    /// # Errors
    /// `bad-arguments`, the whole description is refused: a name below the prefix that is none of `kind`,
    /// `arg.<name>`, `<n>.…`; the same name twice; a node without a kind or with an empty kind; an empty argument
    /// name or one that starts with `about.` (a stored condition never says what it is asked about); parts that do
    /// not count 1, 2, 3 … without a gap (`01` and `+1` are no numbers here); deeper than [`SPEC_DEPTH_MAX`], more
    /// nodes than [`SPEC_NODES_MAX`], more arguments on a node than [`SPEC_ARGS_MAX`]; a kind, name or text longer
    /// than [`SPEC_TEXT_MAX`].
    pub fn from_args(prefix: &str, args: &[Value]) -> Result<Option<Self>, Refusal> {
        let at = at(prefix);
        let mut below: Vec<(&str, &str)> = Vec::new();
        for a in args {
            if let Some(rest) = a.path.strip_prefix(at.as_str()) {
                // A whole tree has at most this many pairs; more is refused before anything is built.
                if below.len() >= SPEC_NODES_MAX * (SPEC_ARGS_MAX + 1) {
                    return Err(bad("the condition is too deep or too large"));
                }
                below.push((rest, a.text.as_str()));
            }
        }
        if below.is_empty() {
            return Ok(None);
        }
        let mut nodes = 0;
        read(&below, 1, &mut nodes).map(Some)
    }
}

/// The prefix as the start of every name: empty stays empty, `condition` becomes `condition.`.
fn at(prefix: &str) -> String {
    if prefix.is_empty() {
        String::new()
    } else {
        format!("{prefix}.")
    }
}

fn bad(detail: &str) -> Refusal {
    Refusal::saying(&kinds::BAD_ARGUMENTS, detail)
}

fn long(text: &str) -> bool {
    text.len() > SPEC_TEXT_MAX
}

/// The rules of ONE node, the same for writing and reading.
#[allow(clippy::result_large_err)]
fn check_node(kind: &str, args: &[Value]) -> Result<(), Refusal> {
    if kind.trim().is_empty() {
        return Err(bad("a condition node has a kind"));
    }
    if args.len() > SPEC_ARGS_MAX
        || long(kind)
        || args.iter().any(|a| long(&a.path) || long(&a.text))
    {
        return Err(bad("the condition is too deep or too large"));
    }
    let mut seen: Vec<&str> = Vec::new();
    for name in args.iter().map(|a| a.path.as_str()) {
        if name.is_empty() || name.starts_with(ABOUT) || seen.contains(&name) {
            return Err(bad(
                "a condition argument has a name, once, and never says about.…",
            ));
        }
        seen.push(name);
    }
    Ok(())
}

/// The part number a name starts with: `2` of `2.kind`. Only the plain decimal form without a leading zero or sign.
fn part_of(name: &str) -> Option<(usize, &str)> {
    let (n, rest) = name.split_once('.')?;
    let plain = !n.is_empty() && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit());
    plain.then(|| n.parse().ok()).flatten().map(|n| (n, rest))
}

/// One node from the pairs whose names are relative to it.
#[allow(clippy::result_large_err)]
fn read(pairs: &[(&str, &str)], depth: usize, nodes: &mut usize) -> Result<ConditionSpec, Refusal> {
    *nodes += 1;
    if depth > SPEC_DEPTH_MAX || *nodes > SPEC_NODES_MAX {
        return Err(bad("the condition is too deep or too large"));
    }
    let mut kind: Option<&str> = None;
    let mut spec = ConditionSpec::default();
    let mut parts: BTreeMap<usize, Vec<(&str, &str)>> = BTreeMap::new();
    for &(name, text) in pairs {
        if name == KIND {
            if kind.replace(text).is_some() {
                return Err(bad("a condition node has ONE kind"));
            }
        } else if let Some(arg) = name.strip_prefix(ARG) {
            spec.args.push(Value::new(arg, text));
        } else if let Some((n, rest)) = part_of(name) {
            parts.entry(n).or_default().push((rest, text));
        } else {
            return Err(bad("not a name of a condition: kind, arg.<name> or <n>.…"));
        }
    }
    kind.unwrap_or_default().clone_into(&mut spec.kind);
    check_node(&spec.kind, &spec.args)?;
    for (i, (n, below)) in parts.iter().enumerate() {
        if *n != i + 1 {
            return Err(bad(
                "the parts of a condition count 1, 2, 3 … without a gap",
            ));
        }
        spec.parts.push(read(below, depth + 1, nodes)?);
    }
    Ok(spec)
}
