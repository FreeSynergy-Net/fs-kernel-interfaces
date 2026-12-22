//! `parent_of` and `place_of` in the fake: read from the node tree and `trashed_from`.
//!
//! Pattern: Guard (the visibility check of `stat` runs first; an unseen entry answers like a missing one).

use super::access::Actor;
use super::read::TRASH;
use super::state::World;
use crate::error::{Error, Result};
use crate::ids::EntryId;
use crate::place::{Parent, Place};

impl World {
    /// `stat`'s check, but every refusal is `NotFound`: an unseen entry looks like a missing one.
    fn seen(&self, a: &Actor, id: &EntryId) -> Result<()> {
        self.stat_of(a, id)
            .map(|_| ())
            .map_err(|_| Error::NotFound(id.clone()))
    }

    pub(super) fn parent_of_node(&self, a: &Actor, id: &EntryId) -> Result<Parent> {
        self.seen(a, id)?;
        let node = self.nodes.get(id.as_str());
        match node {
            None => Ok(Parent::Root(id.clone())),
            Some(n) if n.trashed_from.is_some() => Ok(Parent::Root(EntryId(TRASH.into()))),
            Some(n) => Ok(n.parent.as_ref().map_or_else(
                || Parent::Root(id.clone()),
                |p| Parent::Of(EntryId(p.clone())),
            )),
        }
    }

    pub(super) fn place_of_node(&self, a: &Actor, id: &EntryId) -> Result<Place> {
        self.seen(a, id)?;
        Ok(if id.as_str() == TRASH || self.in_trash(id.as_str()) {
            Place::Trash
        } else {
            Place::Live
        })
    }
}
