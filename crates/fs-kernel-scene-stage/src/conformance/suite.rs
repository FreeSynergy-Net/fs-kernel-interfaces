//! The fixture, the ids of the rows and the suite.
//!
//! Pattern: Strategy - each engine adapter supplies itself behind [`StageFixture`]; the rows know no engine.

use fs_conformance::{Rule, Suite, SuiteId};
use fs_interfaces::object::Node;

use super::row::row;
use super::{rows_changes, rows_show};
use crate::Stage;

/// Whether a fixture could bring about what a row asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provoked {
    /// It happened.
    Done,
    /// This fixture has no way to do it (a proxy without a window).
    CannotHere,
}

/// Pattern: Strategy - one implementor of [`Stage`], as the kit sees it.
pub trait StageFixture {
    /// The stage under test; every row begins with a `show`, which replaces what was there.
    fn stage(&mut self) -> &mut dyn Stage;

    /// Make the person press `node`, which is in the picture.
    fn pick(&mut self, node: &Node) -> Provoked;

    /// Draw one picture with every node in sight.
    fn draw(&mut self) -> Provoked;
}

pub mod rows {
    //! The ids of the rows of [`StageSuite`](super::StageSuite).
    use fs_conformance::RuleId;
    /// A plain scene is shown.
    pub const PLAIN: RuleId = RuleId::new("scene-stage.shows");
    /// A kind without a builder is refused visibly.
    pub const UNKNOWN_KIND: RuleId = RuleId::new("scene-stage.unknown-kind");
    /// A field that cannot be read is refused.
    pub const UNREADABLE: RuleId = RuleId::new("scene-stage.unreadable-field");
    /// A refused scene changes nothing.
    pub const ALL_OR_NOTHING: RuleId = RuleId::new("scene-stage.show-all-or-nothing");
    /// A shown scene replaces the one before.
    pub const REPLACES: RuleId = RuleId::new("scene-stage.show-replaces");
    /// What is not on the stage is not found.
    pub const ADDRESSES: RuleId = RuleId::new("scene-stage.not-found");
    /// A put inserts, and replaces the node of the same identity.
    pub const PUTS: RuleId = RuleId::new("scene-stage.put-replaces");
    /// A removed node takes everything below it.
    pub const SUBTREE: RuleId = RuleId::new("scene-stage.remove-subtree");
    /// Changes run in order and stop at the first that fails.
    pub const IN_ORDER: RuleId = RuleId::new("scene-stage.changes-in-order");
    /// A pick is reported once.
    pub const SIGNALS: RuleId = RuleId::new("scene-stage.signal-once");
    /// Anchors are the labelled nodes of the picture.
    pub const ANCHORS: RuleId = RuleId::new("scene-stage.anchors-labelled");
}
use rows::{
    ADDRESSES, ALL_OR_NOTHING, ANCHORS, IN_ORDER, PLAIN, PUTS, REPLACES, SIGNALS, SUBTREE,
    UNKNOWN_KIND, UNREADABLE,
};

row!(Plain, PLAIN, rows_show::plain);
row!(UnknownKind, UNKNOWN_KIND, rows_show::unknown_kind);
row!(Unreadable, UNREADABLE, rows_show::unreadable);
row!(AllOrNothing, ALL_OR_NOTHING, rows_show::all_or_nothing);
row!(Replaces, REPLACES, rows_show::replaces);
row!(Addresses, ADDRESSES, rows_changes::addresses);
row!(Puts, PUTS, rows_changes::puts);
row!(Subtree, SUBTREE, rows_changes::subtree);
row!(InOrder, IN_ORDER, rows_changes::in_order);
row!(Signals, SIGNALS, rows_changes::signals);
row!(Anchors, ANCHORS, rows_changes::anchors);

/// The rows of [`rows`], for every stage.
#[derive(Clone, Copy, Debug)]
pub struct StageSuite;

impl<F: StageFixture> Suite<F> for StageSuite {
    fn id(&self) -> SuiteId {
        SuiteId::new("scene-stage")
    }

    fn rules(&self) -> Vec<Box<dyn Rule<F>>> {
        vec![
            Box::new(Plain),
            Box::new(UnknownKind),
            Box::new(Unreadable),
            Box::new(AllOrNothing),
            Box::new(Replaces),
            Box::new(Addresses),
            Box::new(Puts),
            Box::new(Subtree),
            Box::new(InOrder),
            Box::new(Signals),
            Box::new(Anchors),
        ]
    }
}
