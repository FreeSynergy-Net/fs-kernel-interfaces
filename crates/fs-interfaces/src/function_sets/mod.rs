//! Function sets: what every kind of record does, what a family of kinds shares (`data/function-sets.txt`).
//!
//! Pattern: Composite in a Registry – a set holds functions and includes other sets; the registry is filled from the data
//! file, a new set or function is a new line there and touches no code. Deviation: a set that states a word of a set it
//! includes replaces that function (the including set wins; two sets that state one word without one including the other
//! are refused, nothing is ranked), so "delete goes into the trash" is data too.
//!
//! A set says THAT a function exists and what it means (its word, what it does to the data, what takes it back). It never
//! says who may: rights, `human only` and the profile of a run stay where they are. The names of the sets are rows of
//! `capabilities.txt` under the topic `set.` ([`capability_of`]); nothing else lists them.

mod model;
mod read;
mod sets;

pub use model::{
    ACCESS_WORDS, CAPABILITY_TOPIC, DELETE_INTO_TRASH_DEFAULT, Fault, Function, FunctionSet,
    SETTING_DELETE_INTO_TRASH, SOURCE, capability_of,
};
pub use sets::FunctionSets;
