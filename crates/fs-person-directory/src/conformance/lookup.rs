//! Rules of the consumer role `PersonLookup`, run against the provider's `PersonDirectory` (every directory is one).
//!
//! Pattern: Template method (rules as plain checks collected in a `Report`).

use super::{ConformanceFixture, Report, Seeds, entry};
use crate::person_directory_v1::{Error, PersonArt, PersonDirectory, PersonRef};
use crate::person_lookup::{AddressMatch, PersonLookup};
use fs_types::{BasicValue, ContactAddress, Reference};

/// Rules that need only the trait: one match, no match, propose through the lookup, display.
pub(super) async fn rules(dir: &dyn PersonDirectory, s: &Seeds, r: &mut Report) {
    let one = PersonLookup::find_by_address(dir, &s.a_address).await;
    r.ensure(
        matches!(&one, Ok(AddressMatch::Found(p)) if p.id == s.a.id),
        "lookup: exactly one entry with the address is Found",
    );
    if let Ok(nobody) = ContactAddress::parse("mailto:zzconf.nobody@example.org") {
        let none = PersonLookup::find_by_address(dir, &nobody).await;
        r.ensure(
            matches!(none, Ok(AddressMatch::NotKnown)),
            "lookup: an unknown address is NotKnown",
        );
    }
    let again =
        PersonLookup::propose(dir, &entry("Other hint", Some("mailto:Conf.A@example.org"))).await;
    r.ensure(
        again.as_ref().is_ok_and(|p| p.id == s.a.id),
        "lookup: propose of a known address returns the existing reference",
    );
    let fresh = entry("Zzconf Fresh", Some("mailto:zzconf.fresh@example.org"));
    let created = PersonLookup::propose(dir, &fresh).await;
    let after = match &fresh.address {
        Some(a) => PersonLookup::find_by_address(dir, a).await.ok(),
        None => None,
    };
    r.ensure(
        matches!((&created, &after), (Ok(p), Some(AddressMatch::Found(f))) if p.id == f.id && p.id != s.a.id),
        "lookup: propose of an unknown address creates one new entry",
    );
    let shown = PersonLookup::display(dir, &s.a).await;
    r.ensure(
        matches!(&shown, Ok(Some(x)) if x.name() == "Zzconf Alpha"),
        "lookup: display shows the current name",
    );
    let ghost = Reference::parse("urn:uuid:00000000-0000-7000-8000-0000deadbeef")
        .ok()
        .map(|id| PersonRef {
            id,
            art: PersonArt::Person,
            abzug: None,
        });
    if let Some(ghost) = ghost {
        r.ensure(
            matches!(PersonLookup::display(dir, &ghost).await, Ok(None)),
            "lookup: display of an unknown reference is None",
        );
    }
}

/// Rule that needs a fixture: two entries with one address are `Ambiguous`, the first is not returned.
pub(super) async fn ambiguous_rule(fx: &dyn ConformanceFixture, r: &mut Report) {
    let text = "mailto:zzconf.twice@example.org";
    let first = fx
        .add_confirmed(PersonArt::Person, "Zzconf Twice One", Some(text))
        .await;
    let second = fx
        .add_confirmed(PersonArt::Profile, "Zzconf Twice Two", Some(text))
        .await;
    let (Some(_), Some(_), Ok(address)) = (first, second, ContactAddress::parse(text)) else {
        r.skip("lookup: fixture cannot add two entries with one address");
        return;
    };
    let dir = fx.directory();
    let both = PersonLookup::find_by_address(dir, &address).await;
    r.ensure(
        matches!(both, Ok(AddressMatch::Ambiguous)),
        "lookup: two entries with one address are Ambiguous, never the first",
    );
    let before = PersonDirectory::find_by_address(dir, &address)
        .await
        .map_or(0, |v| v.len());
    let refused = PersonLookup::propose(dir, &entry("Zzconf Twice Three", Some(text))).await;
    let after = PersonDirectory::find_by_address(dir, &address)
        .await
        .map_or(0, |v| v.len());
    r.ensure(
        matches!(refused, Err(Error::AmbiguousAddress(_))),
        "lookup: propose at an ambiguous address is refused, never the first",
    );
    r.ensure(
        before == 2 && after == 2,
        "lookup: a refused propose creates nothing",
    );
}
