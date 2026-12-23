//! The secret of a proof of sight and its place in a command.
//!
//! Pattern: Value Object - the secret is its own type, so nothing about it is offered by accident (no `==`, no hash, no
//! printing). What a proof is ABOUT stands in `proof`.

use std::fmt;

use super::PROOF_MAX;

/// Pattern: Value Object (opaque) - the text of a proof. It tells nothing by itself; `Debug` never prints it.
///
/// A proof is a secret, so it offers no `==` (not constant time) and no hash (rule 7 of this file: the owner's table
/// finds a proof by a hash of [`Proof::expose`]):
///
/// ```compile_fail,E0369
/// fn same(a: &fs_kernel_interfaces::object::Proof, b: &fs_kernel_interfaces::object::Proof) -> bool {
///     a == b
/// }
/// ```
///
/// ```compile_fail,E0277
/// fn key<T: std::hash::Hash>() {}
/// key::<fs_kernel_interfaces::object::Proof>();
/// ```
#[derive(Clone)]
pub struct Proof(String);

impl Proof {
    /// A proof from its text: 1 to [`PROOF_MAX`] visible ASCII characters, else `None`.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let fits = !text.is_empty() && text.len() <= PROOF_MAX;
        (fits && text.bytes().all(|b| b.is_ascii_graphic())).then(|| Self(text.to_owned()))
    }

    /// The text, for the wire and for the owner's table. Never for a log.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Proof {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Proof(..)")
    }
}

/// Pattern: Value Object - a proof together with the NAME of the parameter of the command it is for. The receiver never
/// guesses which proof belongs to which object: a wrong guess would be a redeem from the right audience, and use the proof up.
///
/// No `==` and no hash, like the [`Proof`] inside it:
///
/// ```compile_fail,E0369
/// fn same(a: &fs_kernel_interfaces::object::Proven, b: &fs_kernel_interfaces::object::Proven) -> bool {
///     a == b
/// }
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Proven {
    param: String,
    proof: Proof,
}

impl Proven {
    /// Made only by [`Command::proving`](super::Command::proving).
    pub(crate) fn new(param: &str, proof: Proof) -> Self {
        Self {
            param: param.to_owned(),
            proof,
        }
    }

    /// The parameter of the command (as `commands.json` names it) whose object the proof is about.
    #[must_use]
    pub fn param(&self) -> &str {
        &self.param
    }

    /// The proof.
    #[must_use]
    pub fn proof(&self) -> &Proof {
        &self.proof
    }
}
