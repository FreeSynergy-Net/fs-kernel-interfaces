//! The generic leaves of a record rule: `field.present`, `field.at-least`, `field.not-equal`, `record.is-anchor` (optional `field`), `sender.is-person`.
//!
//! Pattern: Factory Method in a Registry (beside the combinators of `condition_makers`) - one object per leaf, each a maker of
//! a condition that is already decided. A leaf reads only the FACTS it was asked about ([`Bound::facts`]); it never reads a
//! store and never uses the bus. The word that asks builds the facts itself, in two separate states: `about.stored.field.<name>`
//! (the record as it is stored, with `about.anchor`) and `about.proposed.field.<name>` (what the edit would make, only after
//! the edit was checked), and `about.sender.kind` from the stamp. A rule names the state it reads in its argument `of`
//! (`stored` | `proposed`). A fact that is missing answers `Open`, which a caller counts as `No` (fail closed).
//! Deviation: none.

#![allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract

use crate::module::Refusal;
use crate::module::kinds;
use fs_kernel_decision::Answer;
use fs_kernel_types::Utc;

use super::{
    Answering, Bound, Condition, ConditionMaker, Dispatch, Keyed, Makers, Refused, Registry,
};

/// The keys of the generic record leaves.
pub const RECORD_LEAVES: &[&str] = &[
    "field.present",
    "field.at-least",
    "field.not-equal",
    "record.is-anchor",
    "sender.is-person",
];

/// The fact: the record asked about is the anchor of its store ("me"); `yes` or `no`.
pub const FACT_ANCHOR: &str = "about.anchor";
/// The name of the fact "the reference field `field` of the stored record points to the anchor"; `yes` or `no`,
/// absent when the asker cannot resolve it (field absent, not a reference, target unknown).
#[must_use]
pub fn anchor_ref_fact(field: &str) -> String {
    format!("about.stored.ref.{field}.anchor")
}
/// The fact: what kind of actor sent the command (`person` ...), from the stamp only.
pub const FACT_SENDER_KIND: &str = "about.sender.kind";

/// The name of the fact of a field in a state (`stored` | `proposed`).
#[must_use]
pub fn field_fact(of: &str, field: &str) -> String {
    format!("about.{of}.field.{field}")
}

/// A condition whose answer is known.
struct Decided(Answer);

impl Condition for Decided {
    fn fulfilled<'a>(&'a self, _bus: &'a dyn Dispatch, _at: Utc) -> Answering<'a> {
        Box::pin(std::future::ready(self.0))
    }
}

type Test = fn(&Bound) -> Result<Answer, Refusal>;

/// Pattern: Factory Method - the maker of ONE leaf.
struct Leaf {
    key: &'static str,
    test: Test,
}

fn bad(detail: &str) -> Refusal {
    Refusal::saying(&kinds::BAD_ARGUMENTS, detail)
}

/// The arguments of `bound` in the order of `known`: each exactly once, nothing else.
fn arguments<'a, const N: usize>(
    bound: &'a Bound,
    known: [&str; N],
) -> Result<[&'a str; N], Refusal> {
    let mut found: [Option<&str>; N] = [None; N];
    for argument in bound.args() {
        let place = known.iter().position(|name| *name == argument.path);
        let place = place.ok_or_else(|| bad("an unknown argument"))?;
        if found[place].replace(argument.text.as_str()).is_some() {
            return Err(bad("an argument twice"));
        }
    }
    let mut out = [""; N];
    for (slot, value) in out.iter_mut().zip(found) {
        *slot = value.ok_or_else(|| bad("an argument is missing"))?;
    }
    Ok(out)
}

/// The text of the field `name` in the state `of`; `None`: no such fact was given.
fn field<'a>(bound: &'a Bound, of: &str, name: &str) -> Result<Option<&'a str>, Refusal> {
    if of != "stored" && of != "proposed" {
        return Err(bad("`of` is stored or proposed"));
    }
    Ok(bound.fact(&field_fact(of, name)))
}

fn present(bound: &Bound) -> Result<Answer, Refusal> {
    let [name, of] = arguments(bound, ["name", "of"])?;
    Ok(match field(bound, of, name)? {
        Some(text) if !text.trim().is_empty() => Answer::Yes,
        Some(_) => Answer::No,
        None => Answer::Open,
    })
}

fn at_least(bound: &Bound) -> Result<Answer, Refusal> {
    let [name, of, min] = arguments(bound, ["name", "of", "min"])?;
    let min: i128 = min
        .trim()
        .parse()
        .map_err(|_| bad("`min` is a whole number"))?;
    Ok(match field(bound, of, name)? {
        None => Answer::Open,
        Some(text) => text.trim().parse::<i128>().map_or(Answer::Open, |n| {
            if n >= min { Answer::Yes } else { Answer::No }
        }),
    })
}

fn not_equal(bound: &Bound) -> Result<Answer, Refusal> {
    let [name, of, value] = arguments(bound, ["name", "of", "value"])?;
    Ok(match field(bound, of, name)? {
        None => Answer::Open,
        Some(text) if text == value => Answer::No,
        Some(_) => Answer::Yes,
    })
}

/// The optional `field` of `record.is-anchor`: at most once, nothing else is known.
fn anchor_field(bound: &Bound) -> Result<Option<&str>, Refusal> {
    let mut found = None;
    for argument in bound.args() {
        if argument.path != "field" {
            return Err(bad("an unknown argument"));
        }
        if found.replace(argument.text.as_str()).is_some() {
            return Err(bad("an argument twice"));
        }
    }
    Ok(found)
}

fn is_anchor(bound: &Bound) -> Result<Answer, Refusal> {
    let fact = match anchor_field(bound)? {
        Some(field) => bound.fact(&anchor_ref_fact(field)),
        None => bound.fact(FACT_ANCHOR),
    };
    Ok(match fact {
        Some("yes") => Answer::Yes,
        Some("no") => Answer::No,
        _ => Answer::Open,
    })
}

fn is_person(bound: &Bound) -> Result<Answer, Refusal> {
    arguments(bound, [])?;
    Ok(match bound.fact(FACT_SENDER_KIND) {
        Some("person") => Answer::Yes,
        Some(_) => Answer::No,
        None => Answer::Open,
    })
}

const LEAVES: [Leaf; 5] = [
    Leaf {
        key: "field.present",
        test: present,
    },
    Leaf {
        key: "field.at-least",
        test: at_least,
    },
    Leaf {
        key: "field.not-equal",
        test: not_equal,
    },
    Leaf {
        key: "record.is-anchor",
        test: is_anchor,
    },
    Leaf {
        key: "sender.is-person",
        test: is_person,
    },
];

impl Keyed for Leaf {
    fn key(&self) -> &str {
        self.key
    }
}

impl ConditionMaker for Leaf {
    fn make(&self, bound: &Bound, _makers: &dyn Makers) -> Result<Box<dyn Condition>, Refusal> {
        if !bound.parts().is_empty() {
            return Err(bad("a leaf takes no parts"));
        }
        Ok(Box::new(Decided((self.test)(bound)?)))
    }
}

/// Add the five record leaves to `makers` (the host calls this once, beside `register_combinators`).
///
/// # Errors
/// [`Refused`]: one of the keys is taken already.
pub fn register_record_leaves(makers: &mut Registry<dyn ConditionMaker>) -> Result<(), Refused> {
    for leaf in LEAVES {
        makers.register(Box::new(leaf))?;
    }
    Ok(())
}
