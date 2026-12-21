//! The stamps and the standard world of the rows.
//!
//! Pattern: Builder (plain helpers) - one world, five senders.

use fs_types::contract_name::ProviderName;
use fs_types::{BasicValue, CheckedName, ObjectId, PersonArt, PersonRef, SecretId, Utc};

use super::fixture::{VaultWorld, WorldEntry};
use crate::module::{Actor, Caller, Context, Initiator};
use crate::object::{Command, CommandKey, KindName, ProfileRef, Stamped};
use crate::vault::{AccessName, EntryKind, FieldName};
use crate::vault_capnp::EntryState;

/// Who sends a command the access is asked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sender {
    /// A person themselves.
    Person,
    /// A bot or an AI seat (no run).
    Bot,
    /// A run (workflow step, capture run) on a person's seat.
    Run,
    /// A run a PERSON started, stamped by the door as such (a form submit served inside a run).
    RunByPerson,
    /// A run an AI seat started.
    RunByAi,
}

/// The canary: the value of every entry of the standard world.
#[must_use]
pub fn canary_value() -> Vec<u8> {
    b"CANARY-5d1f9c2e-vault-value".to_vec()
}

fn person() -> PersonRef {
    PersonRef {
        id: fs_types::Reference::parse("urn:uuid:018f3a52-7c1e-7b3a-9d4e-5a6b7c8d9e01")
            .expect("absolute reference"),
        art: PersonArt::Person,
        abzug: None,
    }
}

/// A stamp of `sender`, made at `at` (as the door of a host would make it).
///
/// # Panics
/// Never for the fixed words used here.
#[must_use]
pub fn sender_stamp(sender: Sender, at: Utc) -> Stamped {
    sender_stamp_for(sender, at, "vault.use")
}

/// A stamp of `sender` for the command `key`, made at `at`.
///
/// # Panics
/// Never for the fixed words used here.
#[must_use]
pub fn sender_stamp_for(sender: Sender, at: Utc, key: &str) -> Stamped {
    let caller = Caller::Connection {
        system_id: "1000".into(),
        system_name: None,
    };
    let actor = if sender == Sender::Bot {
        Actor::Bot
    } else {
        Actor::Person
    };
    let who = Context::from_connection(caller, actor, person());
    let command = Command::new(
        KindName::parse("Entry").expect("a kind"),
        "Update",
        &CommandKey::parse(key).expect("a command key"),
    );
    let run = || ProfileRef::named("sealed").expect("a profile");
    if sender == Sender::Run {
        command.stamped_by_run(who, at, run())
    } else if sender == Sender::RunByPerson {
        command.stamped_by_run(who.started_by(Initiator::Person), at, run())
    } else if sender == Sender::RunByAi {
        command.stamped_by_run(who.as_ai(), at, run())
    } else {
        command.stamped_by_connection(who, at)
    }
}

fn kind(word: &str) -> EntryKind {
    EntryKind::parse(word).expect("an entry kind")
}

fn name(text: &str) -> AccessName {
    AccessName::parse(text).expect("an access name")
}

fn provider(text: &str) -> ProviderName {
    ProviderName::parse(text).expect("a provider")
}

fn entry(n: u8, word: &str, allowed: &[&str]) -> WorldEntry {
    WorldEntry {
        id: SecretId::new(ObjectId([n; 16])),
        kind: kind(word),
        state: EntryState::Active,
        allowed: allowed.iter().map(|a| name(a)).collect(),
    }
}

/// The world every row starts from. Entry 1: a stream key the broadcast module may lease. Entry 2: a stream key nobody agreed to
/// yet. Entry 3: a password the broadcast module does NOT run with (it is allowed by name, but its catalog line says stream-key).
///
/// # Panics
/// Never for the fixed words used here.
#[must_use]
pub fn standard_world() -> VaultWorld {
    VaultWorld {
        entries: vec![
            entry(1, "stream-key", &["runner:fs-module-broadcast"]),
            entry(2, "stream-key", &[]),
            entry(3, "password", &["runner:fs-module-broadcast"]),
        ],
        runners: vec![
            (provider("fs-module-broadcast"), vec![kind("stream-key")]),
            (provider("fs-module-other"), vec![kind("password")]),
        ],
        fields: vec![
            (
                provider("fs-vaults"),
                FieldName::parse("vault-list").expect("a field"),
            ),
            (
                provider("fs-broadcast"),
                FieldName::parse("stream-key").expect("a field"),
            ),
        ],
        canary: canary_value(),
    }
}
