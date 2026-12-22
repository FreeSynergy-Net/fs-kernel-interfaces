//! Shared test objects: a small table of six licenses (the rows LC-2 will fill from data), a context, and a driver.

#![allow(dead_code)]
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use fs_kernel_license::kit::Fixture;
use fs_kernel_license::{
    Action, Claim, Duty, KnownPolicies, LicenseKey, Permission, PersonProfileRef, Policy,
    PolicyTable, Provenance, Rule, StatedBy, Term, UseContext,
};
use fs_kernel_types::contract_name::CheckedName;
use fs_kernel_types::{BasicValue, Prose, Reference, Utc};

pub fn term(word: &str) -> Term {
    Term::parse(word).expect("a word")
}

pub fn operand(word: &str) -> fs_kernel_license::Operand {
    fs_kernel_license::Operand::parse(word).expect("a word")
}

pub fn person(name: &str) -> PersonProfileRef {
    let id = Reference::parse(&format!("https://example.org/profiles/{name}")).expect("an IRI");
    PersonProfileRef::new(id)
}

pub fn claim() -> Claim {
    Claim::new(
        Provenance::made_by_me(),
        StatedBy::TheSource,
        Utc::from_millis(0),
        Prose::default(),
    )
}

pub fn around() -> UseContext {
    UseContext::by(person("actor"))
}

pub fn key(text: &str) -> LicenseKey {
    LicenseKey::parse(text).expect("a license")
}

pub fn duty(word: &str) -> Duty {
    Duty::of(term(word))
}

/// The four actions every row below permits.
pub fn four() -> Vec<Action> {
    ["reproduce", "distribute", "derive", "commercialize"]
        .iter()
        .map(|a| term(&format!("odrl:{a}")))
        .collect()
}

/// A policy that permits the four actions, each with `duties`.
pub fn permitting(duties: &[&str]) -> Policy {
    four()
        .into_iter()
        .fold(Policy::nothing(), |policy, action| {
            let with = duties
                .iter()
                .fold(Permission::of(Rule::on(action)), |p, d| {
                    p.with_duty(duty(d))
                });
            policy.permit(with)
        })
}

/// The six licenses, as their texts attach duties.
pub fn six() -> PolicyTable {
    let attribute = "odrl:attribute";
    let share = "odrl:shareAlike";
    PolicyTable::new()
        .with_row(key("CC0-1.0"), permitting(&[]))
        .with_row(key("MIT"), permitting(&[attribute]))
        .with_row(key("Apache-2.0"), permitting(&[attribute]))
        .with_row(key("CC-BY-4.0"), permitting(&[attribute]))
        .with_row(key("CC-BY-SA-4.0"), permitting(&[attribute, share]))
        .with_row(key("ODbL-1.0"), permitting(&[attribute, share]))
        .with_row(
            key("LicenseRef-fs-unstated"),
            Policy::nothing().permit(Permission::of(Rule::on(term("fs:keep-private")))),
        )
}

/// The table, with one row replaced.
pub fn with(table: PolicyTable, name: &str, policy: Policy) -> PolicyTable {
    table.with_row(key(name), policy)
}

/// The kit's fixture: a table and a context.
pub struct Bench<T: KnownPolicies> {
    pub table: T,
    pub context: UseContext,
}

impl<T: KnownPolicies> Fixture for Bench<T> {
    fn table(&self) -> &dyn KnownPolicies {
        &self.table
    }

    fn context(&self) -> &UseContext {
        &self.context
    }
}

pub fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("the kit is ready at once"),
    }
}
