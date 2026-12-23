//! Which `where` a form takes: the check of a [`PageQuery`] against the declaration, before the module is called.
//!
//! Pattern: Guard Clause in ONE place - the server side that turns the wire call into a [`PageQuery`] asks it; a module that
//! never looks at [`PageQuery::filter`] is so never reached with one it did not declare.
//!
//! The declaration is the list `filters` (filter leaf kinds) of a form: the keys of the makers the module hands the wrapper
//! ([`ModuleRead::filters`](super::ModuleRead::filters)); the form's entry in the module's `catalog/forms.json` is the published copy.

use super::{PageQuery, Refusal};
use crate::module::kinds;
use crate::object::{COMBINATORS, ConditionSpec};

impl PageQuery {
    /// Whether this query may go to the module: `filters` are the filter leaf kinds declared for [`PageQuery::form`]
    /// (empty = the form cannot be filtered). A query without a `where` always may. It checks the borders of the contract
    /// ([`ConditionSpec::within_borders`]) and the declaration: a wrong
    /// argument of a leaf or number of parts of a combinator is refused by the makers when the description is built
    /// ([`ConditionMaker`](crate::object::ConditionMaker)).
    ///
    /// # Errors
    /// `unsupported` (501): a `where` for a form without `filters`. `bad-arguments` (400): a leaf kind that is not
    /// declared, a node with parts that is no combinator, an `about.` argument sent by the caller, or a description beyond
    /// the borders.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn admit_filter(&self, filters: &[String]) -> Result<(), Refusal> {
        let Some(spec) = &self.filter else {
            return Ok(());
        };
        if filters.is_empty() {
            return Err(Refusal::saying(
                &kinds::UNSUPPORTED,
                "this form cannot be filtered",
            ));
        }
        // The borders first: the two checks after them walk the whole tree.
        if !spec.within_borders() || spec.is_bound() || !declared(spec, filters) {
            return Err(Refusal::saying(
                &kinds::BAD_ARGUMENTS,
                "not a filter of this form",
            ));
        }
        Ok(())
    }
}

fn declared(spec: &ConditionSpec, filters: &[String]) -> bool {
    if spec.parts.is_empty() {
        !COMBINATORS.contains(&spec.kind.as_str()) && filters.contains(&spec.kind)
    } else {
        COMBINATORS.contains(&spec.kind.as_str()) && spec.parts.iter().all(|p| declared(p, filters))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::Value;
    use crate::object::Keyed as _;

    fn spec(kind: &str, parts: Vec<ConditionSpec>) -> ConditionSpec {
        ConditionSpec {
            kind: kind.into(),
            args: Vec::new(),
            parts,
        }
    }

    fn kind_of(q: &PageQuery, filters: &[&str]) -> Option<String> {
        let filters: Vec<String> = filters.iter().map(|f| (*f).to_owned()).collect();
        q.admit_filter(&filters)
            .err()
            .map(|r| r.kind().key().to_owned())
    }

    #[test]
    fn only_declared_leaves_reach_the_module() {
        let plain = PageQuery::default();
        assert_eq!(kind_of(&plain, &[]), None);
        let leaf = || spec("field", Vec::new());
        let ok = PageQuery::default().only(spec("not", vec![leaf()]));
        assert_eq!(kind_of(&ok, &["field"]), None);
        assert_eq!(kind_of(&ok, &[]).as_deref(), Some("unsupported"));
        let mut bound = leaf();
        bound.args.push(Value::new("about.record", "r1"));
        for bad in [
            spec("member", Vec::new()),
            spec("any", vec![leaf(), spec("member", Vec::new())]),
            spec("field", vec![leaf()]),
            spec("all", Vec::new()),
            bound,
        ] {
            let q = PageQuery::default().only(bad);
            assert_eq!(
                kind_of(&q, &["field", "all"]).as_deref(),
                Some("bad-arguments")
            );
        }
    }
}
