//! Rules of the consumer role `PersonLookup`, run against the provider's `PersonDirectory` (every directory is one).
//!
//! Pattern: Template method (rules as plain checks collected in a `Report`).

use super::{ConformanceFixture, Report, Seeds, entry};
use crate::person_directory_v1::{PersonArt, PersonDirectory, PersonRef};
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
    let both = PersonLookup::find_by_address(fx.directory(), &address).await;
    r.ensure(
        matches!(both, Ok(AddressMatch::Ambiguous)),
        "lookup: two entries with one address are Ambiguous, never the first",
    );
}
