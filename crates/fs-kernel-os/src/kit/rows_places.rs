//! The rows about places: K5 and K6.
//!
//! Pattern: Conformance suite - one function per row.

use std::path::PathBuf;

use crate::{Anchor, PlaceRefusal, Places, SessionPerson};

/// Pattern: Test fixture (Template Method hooks) - what the places rows are asked: the places under test, and the facts the fixture sets up.
pub trait PlacesFixture {
    /// The places under test.
    fn places(&self) -> &dyn Places;
    /// The floors every system anchor must lie under.
    fn floors(&self) -> Vec<Anchor>;
    /// Two different persons.
    fn persons(&self) -> (SessionPerson, SessionPerson);
    /// Sets the environment a careless implementation would read (a data directory pointing elsewhere).
    fn poison_environment(&self);
    /// A program below a system place, no link, owner-only.
    fn good(&self) -> PathBuf;
    /// A program outside every system place.
    fn outside(&self) -> PathBuf;
    /// A program with a link on the way.
    fn linked(&self) -> PathBuf;
    /// A program writable by others.
    fn writable(&self) -> PathBuf;
}

/// K5: `Places::trusted` makes a program of the good one and refuses the outside one, the link and the writable one.
#[must_use]
pub fn check_trusted(fixture: &dyn PlacesFixture) -> Vec<&'static str> {
    let places = fixture.places();
    let mut broken = Vec::new();
    if places.trusted(&fixture.good()).is_err() {
        broken.push("K5 a program below a system place is trusted");
    }
    if places.trusted(&fixture.outside()) != Err(PlaceRefusal::Outside) {
        broken.push("K5 a program outside the system places is refused");
    }
    if places.trusted(&fixture.linked()) != Err(PlaceRefusal::LinkOnTheWay) {
        broken.push("K5 a link on the way is refused");
    }
    if places.trusted(&fixture.writable()) != Err(PlaceRefusal::WritableByOthers) {
        broken.push("K5 a file writable by others is refused");
    }
    if places.trusted(std::path::Path::new("relative/program")) != Err(PlaceRefusal::NotAbsolute) {
        broken.push("K5 a relative path is refused");
    }
    broken
}

/// K6: the system anchors lie under the floors, the anchors of two persons never overlap, and an environment variable is
/// ignored.
#[must_use]
pub fn check_places(fixture: &dyn PlacesFixture) -> Vec<&'static str> {
    let places = fixture.places();
    let mut broken = Vec::new();
    let floors = fixture.floors();
    let under = |anchor: &Anchor| floors.iter().any(|floor| floor.holds(anchor.path()));
    if !places.system().all().into_iter().all(under) {
        broken.push("K6 every system anchor lies under the floors of the family");
    }
    let (first, second) = fixture.persons();
    let (Ok(one), Ok(two)) = (places.person(&first), places.person(&second)) else {
        return vec!["K6 the anchors of a known person can be named"];
    };
    if one.overlaps(&two) {
        broken.push("K6 the anchors of two persons never overlap");
    }
    fixture.poison_environment();
    if places.person(&first) != Ok(one) {
        broken.push("K6 no anchor is read from an environment variable");
    }
    broken
}
