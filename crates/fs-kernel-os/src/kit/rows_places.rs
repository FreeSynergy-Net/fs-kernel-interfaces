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
    /// The proof of the fixture: a program of ours (the kernel's `trust_program` over real files; a fake over its facts).
    ///
    /// # Errors
    /// The first rule that does not hold.
    fn trusted(&self, path: &std::path::Path) -> Result<crate::TrustedProgram, PlaceRefusal>;
    /// The proof of the fixture: a tool of the system.
    ///
    /// # Errors
    /// The first rule that does not hold.
    fn system_tool(&self, path: &std::path::Path) -> Result<crate::TrustedProgram, PlaceRefusal>;
    /// A program below a system place, no link, owner-only.
    fn good(&self) -> PathBuf;
    /// A program outside every system place.
    fn outside(&self) -> PathBuf;
    /// A program with a link on the way.
    fn linked(&self) -> PathBuf;
    /// A program writable by others.
    fn writable(&self) -> PathBuf;
    /// A tool of the system below a tools place, owned by root, no link, not writable by others.
    fn tool_good(&self) -> PathBuf;
    /// A root-owned tool outside every tools place.
    fn tool_outside(&self) -> PathBuf;
    /// A tool with a link on the way.
    fn tool_linked(&self) -> PathBuf;
    /// A tool writable by others.
    fn tool_writable(&self) -> PathBuf;
    /// A tool below a tools place that is NOT owned by root.
    fn tool_user_owned(&self) -> PathBuf;
}

/// K5: `Places::trusted` makes a program of the good one and refuses the outside one, the link and the writable one.
#[must_use]
pub fn check_trusted(fixture: &dyn PlacesFixture) -> Vec<&'static str> {
    let mut broken = Vec::new();
    if fixture.trusted(&fixture.good()).is_err() {
        broken.push("K5 a program below a system place is trusted");
    }
    if fixture.trusted(&fixture.outside()) != Err(PlaceRefusal::Outside) {
        broken.push("K5 a program outside the system places is refused");
    }
    if fixture.trusted(&fixture.linked()) != Err(PlaceRefusal::LinkOnTheWay) {
        broken.push("K5 a link on the way is refused");
    }
    if fixture.trusted(&fixture.writable()) != Err(PlaceRefusal::WritableByOthers) {
        broken.push("K5 a file writable by others is refused");
    }
    if fixture.trusted(std::path::Path::new("relative/program")) != Err(PlaceRefusal::NotAbsolute) {
        broken.push("K5 a relative path is refused");
    }
    broken
}

/// K17: `Places::system_tool` makes a tool of the good one and refuses the outside one, the link, the writable one, the one that
/// root does not own, and a relative path; a tool is no program of ours (`trusted` refuses it) and a program of ours is no tool.
#[must_use]
pub fn check_system_tool(fixture: &dyn PlacesFixture) -> Vec<&'static str> {
    use crate::ProgramOrigin;

    let mut broken = Vec::new();
    match fixture.system_tool(&fixture.tool_good()) {
        Ok(tool) if tool.origin() == ProgramOrigin::SystemTool => {}
        _ => broken.push("K17 a root-owned tool below a tools place is a system tool"),
    }
    if fixture.system_tool(&fixture.tool_outside()) != Err(PlaceRefusal::Outside) {
        broken.push("K17 a tool outside the tools places is refused");
    }
    if fixture.system_tool(&fixture.tool_linked()) != Err(PlaceRefusal::LinkOnTheWay) {
        broken.push("K17 a link on the way to a tool is refused");
    }
    if fixture.system_tool(&fixture.tool_writable()) != Err(PlaceRefusal::WritableByOthers) {
        broken.push("K17 a tool writable by others is refused");
    }
    if fixture.system_tool(&fixture.tool_user_owned()) != Err(PlaceRefusal::NotOwnedByRoot) {
        broken.push("K17 a tool that root does not own is refused");
    }
    if fixture.system_tool(std::path::Path::new("apt-get")) != Err(PlaceRefusal::NotAbsolute) {
        broken.push("K17 a tool named without a path is refused (never a search of PATH)");
    }
    if fixture.trusted(&fixture.tool_good()).is_ok() {
        broken.push("K17 a tool of the system is no program of ours");
    }
    if fixture.system_tool(&fixture.good()).is_ok() {
        broken.push("K17 a program of ours is no tool of the system");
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
