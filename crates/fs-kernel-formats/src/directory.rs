//! The directory a graph is built from: families, formats and the order, behind a proof that the directory was checked.
//!
//! Pattern: Strategy (the source of a directory is a trait; the reader of the signed catalog implements it) with a proof carried by the
//! source: [`fs_kernel_signing::Verified`] is made only by a verifier, so a source without a checked directory cannot be written.
//! Deviation: the proof says WHICH bytes were checked (digest, key), not what the lists contain; a reader builds its lists from exactly
//! those bytes and holds the proof next to them (a reviewer checks that in the reader). The purpose of the signature is checked by the
//! verifier before it makes a `Verified`.

use fs_kernel_signing::{Purpose, Verified};

use crate::{AttachRefused, FamilyKey, FormatGraph, FormatNode, Limits, Merge, Order};

/// A checked directory. Implemented by the reader of the signed catalog, not by a format.
pub trait DirectorySource {
    /// The proof that the bytes these lists were read from were checked.
    fn proof(&self) -> &Verified;
    /// The families, each with the families above it; parents come before their children.
    fn families(&self) -> Vec<(FamilyKey, Vec<FamilyKey>)>;
    /// The formats that ask to attach.
    fn formats(&self) -> Vec<FormatNode>;
    /// The directory's order among candidates (data, never a rank of a format).
    fn order(&self) -> Order;
}

/// What a directory built.
#[derive(Debug)]
pub struct Loaded {
    /// The graph.
    pub graph: FormatGraph,
    /// The directory's order.
    pub order: Order,
}

impl Merge {
    /// Build the graph of a checked directory: families first, then the formats under them. The proof must be for the purpose the
    /// caller `expected` (the catalog's); a proof for another purpose builds nothing.
    ///
    /// # Errors
    /// [`AttachRefused::WrongProof`] when the proof is for another purpose; else [`AttachRefused`] for the first family or format the
    /// graph refuses; nothing is built.
    pub fn from_directory(
        source: &dyn DirectorySource,
        expected: &Purpose,
        limits: Limits,
    ) -> Result<Loaded, AttachRefused> {
        let found = source.proof().purpose();
        if found != expected {
            return Err(AttachRefused::WrongProof {
                expected: expected.to_string(),
                found: found.to_string(),
            });
        }
        let mut merge = Self::begin(limits);
        for (family, above) in source.families() {
            merge.family(&family, &above)?;
        }
        for node in source.formats() {
            merge.attach(node)?;
        }
        Ok(Loaded {
            graph: merge.finish(),
            order: source.order(),
        })
    }
}
