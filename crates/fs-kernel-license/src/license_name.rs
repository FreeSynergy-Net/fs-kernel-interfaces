//! The name of a license: an SPDX expression.
//!
//! Pattern: Value Object + Adapter - a parsed SPDX expression (the `spdx` crate inside), text in once at the edge.

use std::fmt;

use spdx::expression::{ExprNode, Operator};

use crate::{LicenseKey, LicenseProblem};

/// Pattern: Value Object + Adapter - a parsed SPDX license expression (`MIT`, `MIT OR Apache-2.0`,
/// `Apache-2.0 AND MIT`, `GPL-2.0-only WITH Classpath-exception-2.0`). The meaning of `OR` (the licensee's choice), `AND`
/// (both apply) and `WITH` (an exception) is fixed by the SPDX standard.
#[derive(Clone)]
pub struct LicenseName(spdx::Expression);

impl LicenseName {
    /// The expression written in `text`.
    ///
    /// # Errors
    /// `Empty`; `Syntax`: not an SPDX expression (`MIT OR` is not).
    pub fn parse(text: &str) -> Result<Self, LicenseProblem> {
        if text.trim().is_empty() {
            return Err(LicenseProblem::Empty);
        }
        spdx::Expression::parse(text)
            .map(Self)
            .map_err(|e| LicenseProblem::Syntax {
                from: e.span.start,
                to: e.span.end,
            })
    }

    /// The expression as written, for the outer edge only (wire, file, message).
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    /// Every license of the expression, in written order.
    pub(crate) fn leaves(&self) -> impl Iterator<Item = LicenseKey> + '_ {
        self.0.requirements().map(|one| {
            LicenseKey::new(
                one.req.license.to_string(),
                one.req.addition.as_ref().map(ToString::to_string),
            )
        })
    }

    /// The ways to satisfy the expression: one set of licenses per alternative of an `OR`; the licenses of one set all
    /// apply (`AND`). Each set sorted, each license once; the list sorted, each set once.
    pub(crate) fn alternatives(&self) -> Vec<Vec<LicenseKey>> {
        let mut stack: Vec<Vec<Vec<LicenseKey>>> = Vec::new();
        for node in self.0.iter() {
            match node {
                ExprNode::Req(one) => stack.push(vec![vec![LicenseKey::new(
                    one.req.license.to_string(),
                    one.req.addition.as_ref().map(ToString::to_string),
                )]]),
                ExprNode::Op(op) => {
                    let (Some(right), Some(left)) = (stack.pop(), stack.pop()) else {
                        continue;
                    };
                    stack.push(match op {
                        Operator::Or => left.into_iter().chain(right).collect(),
                        Operator::And => left
                            .iter()
                            .flat_map(|l| right.iter().map(move |r| [l.as_slice(), r].concat()))
                            .collect(),
                    });
                }
            }
        }
        let mut all = stack.pop().unwrap_or_default();
        for set in &mut all {
            set.sort();
            set.dedup();
        }
        all.sort();
        all.dedup();
        all
    }
}

impl PartialEq for LicenseName {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for LicenseName {}

impl fmt::Debug for LicenseName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "LicenseName({})", self.as_str())
    }
}

impl fmt::Display for LicenseName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
