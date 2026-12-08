//! The makers of the four combinators: `all`, `any`, `one`, `not`.
//!
//! Pattern: Factory Method in a Registry - the combinators are makers like any other ([`ConditionMaker`]): a module
//! registers them beside its own leaves ([`register_combinators`]) and a description with parts then builds through
//! the lookup the caller passed ([`Makers`](super::Makers)), which is that registry or one laid over it. One type, four objects: what differs is the key and how the built parts are joined.
//!
//! A combinator takes parts and nothing else: an argument on it is refused (the facts a description is asked about
//! go to the leaves, [`ConditionSpec::about`](super::ConditionSpec::about)), `not` takes exactly one part, the others at least one, and a part of
//! a kind nobody registered refuses the whole description.

use crate::module::Refusal;
use crate::module::kinds;

use super::{
    All, Any, Bound, Condition, ConditionMaker, Keyed, Makers, Not, One, Refused, Registry,
    SPEC_DEPTH_MAX, SPEC_NODES_MAX,
};

/// The keys of the combinators; every other kind of a description is a leaf.
pub const COMBINATORS: &[&str] = &["all", "any", "one", "not"];

type Parts = Vec<Box<dyn Condition>>;
type Join = fn(Parts) -> Result<Box<dyn Condition>, Refusal>;

/// Pattern: Factory Method - the maker of ONE combinator.
struct Combinator {
    key: &'static str,
    join: Join,
}

fn bad(detail: &str) -> Refusal {
    Refusal::saying(&kinds::BAD_ARGUMENTS, detail)
}

#[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
fn all(parts: Parts) -> Result<Box<dyn Condition>, Refusal> {
    Ok(Box::new(All::of(parts)?))
}

#[allow(clippy::result_large_err)]
fn any(parts: Parts) -> Result<Box<dyn Condition>, Refusal> {
    Ok(Box::new(Any::of(parts)?))
}

#[allow(clippy::result_large_err)]
fn one(parts: Parts) -> Result<Box<dyn Condition>, Refusal> {
    Ok(Box::new(One::of(parts)?))
}

#[allow(clippy::result_large_err)]
fn not(mut parts: Parts) -> Result<Box<dyn Condition>, Refusal> {
    match (parts.pop(), parts.is_empty()) {
        (Some(only), true) => Ok(Box::new(Not::of(only))),
        _ => Err(bad("`not` takes exactly one part")),
    }
}

/// The four objects, in the order of [`COMBINATORS`].
const MAKERS: [Combinator; 4] = [
    Combinator {
        key: "all",
        join: all,
    },
    Combinator {
        key: "any",
        join: any,
    },
    Combinator {
        key: "one",
        join: one,
    },
    Combinator {
        key: "not",
        join: not,
    },
];

/// How many nodes `bound` has and how deep it is; stops counting once a bound is passed.
fn size(bound: &Bound, depth: usize, nodes: &mut usize) -> bool {
    *nodes += 1;
    depth <= SPEC_DEPTH_MAX
        && *nodes <= SPEC_NODES_MAX
        && bound.parts().iter().all(|p| size(p, depth + 1, nodes))
}

impl Keyed for Combinator {
    fn key(&self) -> &str {
        self.key
    }
}

impl ConditionMaker for Combinator {
    #[allow(clippy::result_large_err)]
    fn make(&self, bound: &Bound, makers: &dyn Makers) -> Result<Box<dyn Condition>, Refusal> {
        if !bound.args().is_empty() {
            return Err(bad("a combinator takes parts, no arguments"));
        }
        // The same bounds as the flat form, for a description that did not come through it. They are measured on the
        // description before the lookup is asked, so no lookup can widen them.
        if !size(bound, 1, &mut 0) {
            return Err(bad("the condition is too deep or too large"));
        }
        let parts = bound
            .parts()
            .iter()
            .map(|part| {
                makers
                    .get(part.kind())
                    .ok_or_else(|| Refusal::saying(&kinds::UNKNOWN_PART, "no maker for a part"))?
                    .make(part, makers)
            })
            .collect::<Result<Parts, Refusal>>()?;
        (self.join)(parts)
    }
}

/// Add the four combinators to `makers` (a module calls this once, beside the registration of its own leaves).
///
/// # Errors
/// [`Refused`]: one of the four keys is taken already - a module never brings its own `all` or `not`.
pub fn register_combinators(makers: &mut Registry<dyn ConditionMaker>) -> Result<(), Refused> {
    for maker in MAKERS {
        makers.register(Box::new(maker))?;
    }
    Ok(())
}
