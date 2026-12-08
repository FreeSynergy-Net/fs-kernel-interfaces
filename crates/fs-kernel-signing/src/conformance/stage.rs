//! The refusing rows of the byte `Stage`.
//!
//! Pattern: Strategy - each implementor supplies its stage, already filled, behind [`StageFixture`].

use fs_conformance::{Rule, Suite, SuiteId};

use super::row::{Checked, hold, row};
use crate::{Digest, Stage};

/// What the fixture did with its stage before the run.
#[derive(Clone, Debug)]
pub struct StageCase {
    /// Put in and waiting.
    pub waiting: Digest,
    /// Put in and taken out again by the module.
    pub taken: Digest,
    /// Never put in.
    pub never: Digest,
}

/// Pattern: Strategy - one implementor of [`Stage`], as the kit sees it.
pub trait StageFixture {
    /// The stage, filled as [`StageCase`] says.
    fn stage(&self) -> &dyn Stage;
    /// What was done.
    fn case(&self) -> &StageCase;
}

pub mod rows {
    //! The ids of the rows of [`StageSuite`](super::StageSuite).
    use fs_conformance::RuleId;
    /// What was never put in is not handed out, also while something else waits.
    pub const NEVER: RuleId = RuleId::new("byte-stage.unknown-is-none");
    /// What waits comes out under the hash of its proof; without it the other rows prove nothing.
    pub const OWN_HASH: RuleId = RuleId::new("byte-stage.under-its-own-hash");
    /// What was taken out is gone.
    pub const TAKEN: RuleId = RuleId::new("byte-stage.taken-is-gone");
}
use rows::{NEVER, OWN_HASH, TAKEN};

fn never<F: StageFixture>(f: &mut F) -> Checked {
    hold(
        f.stage().staged(&f.case().never).is_none(),
        "handed out under a hash nobody put in",
    )
}

fn own_hash<F: StageFixture>(f: &mut F) -> Checked {
    let wanted = &f.case().waiting;
    hold(
        f.stage()
            .staged(wanted)
            .is_some_and(|s| s.verified().digest() == wanted),
        "what waits is not handed out under the hash of its proof",
    )
}

fn taken<F: StageFixture>(f: &mut F) -> Checked {
    hold(
        f.stage().staged(&f.case().taken).is_none(),
        "handed out after it was taken",
    )
}

row!(Never, StageFixture, NEVER, never);
row!(OwnHash, StageFixture, OWN_HASH, own_hash);
row!(Taken, StageFixture, TAKEN, taken);

/// The rows of [`rows`], for every byte stage.
#[derive(Clone, Copy, Debug)]
pub struct StageSuite;

impl<F: StageFixture> Suite<F> for StageSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("byte-stage")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![Box::new(Never), Box::new(OwnHash), Box::new(Taken)]
    }
}
