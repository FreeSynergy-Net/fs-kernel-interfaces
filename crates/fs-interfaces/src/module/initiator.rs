//! Who STARTED what a context belongs to: the initiator, stamped by the door only.
//!
//! Pattern: Value Object + Context Object stamp - the initiator is one value read in ONE place, [`Audience::decide`]
//! (`not_ai`); the door writes it once, keep-first, as it writes the program and the module seat. Deviation: `Actor` stays
//! `Person | Bot` (a new `Actor::Ai` is a breaking change, left for the next breaking line); the AI sort is this stamp.
//!
//! [`Audience::decide`]: fs_kernel_decision::Decide::decide

use super::{Actor, Connection, Context};

/// Pattern: Value Object - who started a connection or a run: the one thing `not_ai` asks. Never a bool. The door maps what it
/// attested to it in ONE place (a person -> `Person`, an AI -> `Ai`, a module -> `Module`, anything else -> `Unknown`).
/// A run copies the initiator of its parent; nothing down a chain can make it "more human".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Initiator {
    /// A person, themselves or through a run they started.
    Person,
    /// An AI seat, or a run an AI seat started.
    Ai,
    /// A module's seat (never a person).
    Module,
    /// The door could not tell. Counts as the worst case: it fails closed, exactly like `Ai`.
    Unknown,
}

impl Context {
    /// The same context, stamped with who started it. ONLY the door calls this, with what IT attested (never from an
    /// argument, the frame or the wire; nothing of it is sent over a wire): a run seat takes the initiator of its run,
    /// which a child run copies from its parent. A context that already has one KEEPS it, as at [`Context::in_run`]: replacing it
    /// could turn an AI's chain into a person's.
    #[must_use]
    pub fn started_by(mut self, who: Initiator) -> Self {
        self.initiator.get_or_insert(who);
        self
    }

    /// The same context as the seat of an AI. ONLY the door calls this, where its connection says that an AI sits behind it.
    /// Keep-first, as [`Context::started_by`] (it is the same stamp, with the one value `Ai`).
    #[must_use]
    pub fn as_ai(self) -> Self {
        self.started_by(Initiator::Ai)
    }

    /// The same person at their own seat, over ANOTHER living connection `own` (a person's second connection: for example the
    /// host connection of a program that works for them). Every field is copied, the initiator stamp included; only the
    /// connection is swapped. `None` unless [`Context::in_person`] AND the initiator is a person: a run (also one that only carries a run mark), a module seat and an AI seat (stamped `Ai`, though the actor is a person) get no copy. Only the
    /// layer that owns `own` calls this; it moves nothing onto a connection the caller does not own.
    #[must_use]
    pub fn reconnected(&self, own: &Connection) -> Option<Self> {
        if !self.in_person() || self.initiator() != Initiator::Person || self.run_mark.is_some() {
            return None;
        }
        let mut copy = self.clone();
        copy.link = own.link();
        Some(copy)
    }

    /// Who started this connection or run: the stamp of the door; without a stamp a module seat is `Module`, a person's own
    /// connection is `Person`, and everything else (a bot, a run nobody stamped) is `Unknown`. The ONE reader is the audience
    /// `not_ai`; a module never decides a right by it.
    #[must_use]
    pub fn initiator(&self) -> Initiator {
        if let Some(stamped) = self.initiator {
            return stamped;
        }
        if self.run.is_some() {
            return Initiator::Unknown;
        }
        if self.module.is_some() {
            return Initiator::Module;
        }
        match self.actor {
            Actor::Person => Initiator::Person,
            _ => Initiator::Unknown,
        }
    }
}
