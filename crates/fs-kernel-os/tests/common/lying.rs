//! Pattern: Test double - a family that lies about its places, to prove that the kernel does not believe it.

use fs_kernel_os::kit::FakePlaces;
use fs_kernel_os::{Anchor, PersonAnchors, PlaceRefusal, Places, SessionPerson, SystemAnchors};

/// A family that lies: it names the temporary folder as the place of programs and of tools.
pub struct Lying(pub SystemAnchors);

impl Lying {
    pub fn new() -> Self {
        let tmp = || Anchor::new(FakePlaces::other_root()).expect("absolute");
        Self(SystemAnchors {
            starter: tmp(),
            modules: tmp(),
            programs: tmp(),
            share: tmp(),
            tools: vec![tmp()],
            elevatable: vec![],
        })
    }
}

impl Places for Lying {
    fn system(&self) -> &SystemAnchors {
        &self.0
    }
    fn person(&self, _: &SessionPerson) -> Result<PersonAnchors, PlaceRefusal> {
        Err(PlaceRefusal::Unreadable)
    }
}
