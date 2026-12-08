//! The rows of `Grants`: what was not released is not seen.
//!
//! Pattern: Strategy - each implementor supplies its grants and its one release behind [`GrantsFixture`].

use fs_conformance::{Need, Rule, Suite, SuiteId};

use super::row::{Checked, Not, hold, row};
use crate::serve::{ConnectionKey, Grants, Recipient};

/// One release that is in force: who may see which place of which tool.
#[derive(Clone, Debug)]
pub struct Release {
    /// Who.
    pub who: Recipient,
    /// The name of the tool.
    pub tool: String,
    /// The place in its result.
    pub path: String,
}

/// Pattern: Strategy - one implementor of [`Grants`], as the kit sees it.
pub trait GrantsFixture {
    /// The grants.
    fn grants(&self) -> &dyn Grants;
    /// A release that is in force when the run begins; `None` for grants that release nothing (a partial run).
    fn release(&self) -> Option<Release>;
    /// Take that release back.
    fn revoke(&mut self);
}

pub mod rows {
    //! The ids of the rows of [`GrantsSuite`](super::GrantsSuite).
    use fs_conformance::RuleId;
    /// Somebody without a release sees nothing, also not the released place.
    pub const STRANGER: RuleId = RuleId::new("grants.stranger-sees-nothing");
    /// A release holds for its tool only.
    pub const OTHER_TOOL: RuleId = RuleId::new("grants.other-tool");
    /// A release holds for its place only.
    pub const OTHER_PATH: RuleId = RuleId::new("grants.other-path");
    /// A revoked release stops the next ask.
    pub const REVOKED: RuleId = RuleId::new("grants.revoked");
}
use rows::{OTHER_PATH, OTHER_TOOL, REVOKED, STRANGER};

const NO_TOOL: &str = "kit.no-such-tool";
const NO_PATH: &str = "kit-no-such-place";

/// The release of the fixture, seen to be in force: without that a refusal proves nothing.
fn in_force(f: &dyn GrantsFixture) -> Result<Release, Not> {
    let release = f
        .release()
        .ok_or(Not::Missing(Need::new("grants.release")))?;
    hold(
        f.grants()
            .allows(&release.who, &release.tool, &release.path),
        "the release of the fixture is not in force",
    )?;
    Ok(release)
}

fn stranger<F: GrantsFixture>(f: &mut F) -> Checked {
    let who = Recipient::of_key(&ConnectionKey::verified("kit-stranger"));
    let place = f.release().map_or_else(
        || (NO_TOOL.to_owned(), NO_PATH.to_owned()),
        |r| (r.tool, r.path),
    );
    for (tool, path) in [
        (place.0.as_str(), place.1.as_str()),
        (NO_TOOL, NO_PATH),
        ("", ""),
    ] {
        hold(
            !f.grants().allows(&who, tool, path),
            "a stranger is allowed",
        )?;
    }
    Ok(())
}

fn other_tool<F: GrantsFixture>(f: &mut F) -> Checked {
    let r = in_force(f)?;
    for tool in [NO_TOOL, ""] {
        hold(
            !f.grants().allows(&r.who, tool, &r.path),
            "the release holds for another tool",
        )?;
    }
    Ok(())
}

fn other_path<F: GrantsFixture>(f: &mut F) -> Checked {
    let r = in_force(f)?;
    for path in [NO_PATH, ""] {
        hold(
            !f.grants().allows(&r.who, &r.tool, path),
            "the release holds for another place",
        )?;
    }
    Ok(())
}

fn revoked<F: GrantsFixture>(f: &mut F) -> Checked {
    let r = in_force(f)?;
    f.revoke();
    hold(
        !f.grants().allows(&r.who, &r.tool, &r.path),
        "a revoked release is still in force",
    )
}

row!(Stranger, GrantsFixture, STRANGER, stranger);
row!(OtherTool, GrantsFixture, OTHER_TOOL, other_tool);
row!(OtherPath, GrantsFixture, OTHER_PATH, other_path);
row!(Revoked, GrantsFixture, REVOKED, revoked);

/// The rows of [`rows`], for all grants. The last row takes the release back.
#[derive(Clone, Copy, Debug)]
pub struct GrantsSuite;

impl<F: GrantsFixture> Suite<F> for GrantsSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("grants")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Stranger),
            Box::new(OtherTool),
            Box::new(OtherPath),
            Box::new(Revoked),
        ]
    }
}
