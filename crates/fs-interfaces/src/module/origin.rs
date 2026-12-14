//! Where a change came from.
//!
//! Pattern: Value Object - made once by its constructor, then only read.

/// Where a change came from (`introduce` gave program and instance, never a right; `person` is from the connection).
///
/// The fields are private and there is no `Default`: an origin is made by [`Origin::new`] or [`Origin::untold`] and then only read. Honest limit:
/// `new` is `pub`, so the type does not stop a module from building one with another person; the gate `doors` lists who may
/// call it (the change values of `fs-kernel-service-kit`).
///
/// ```compile_fail,E0616
/// fn forge(origin: &mut fs_kernel_interfaces::module::Origin) {
///     origin.person = "urn:uuid:other".into();
/// }
/// ```
///
/// ```compile_fail,E0599
/// let nobody = fs_kernel_interfaces::module::Origin::default();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Origin {
    person: String,
    program: String,
    instance: String,
    device: String,
}

impl Origin {
    /// An origin of `person` with program, instance and device (empty allowed).
    #[must_use]
    pub fn new(person: &str, program: &str, instance: &str, device: &str) -> Self {
        Self {
            person: person.into(),
            program: program.into(),
            instance: instance.into(),
            device: device.into(),
        }
    }

    /// The origin that tells nothing: person, program, instance and device are all empty. For an exit that must not say
    /// where a change came from (the door, which empties the origin of the change in between in an outgoing conflict).
    /// It names nobody and takes nothing, so no caller can put a person into it.
    ///
    /// ```
    /// let untold = fs_kernel_interfaces::module::Origin::untold();
    /// assert_eq!([untold.person(), untold.program(), untold.instance(), untold.device()], [""; 4]);
    /// ```
    #[must_use]
    pub fn untold() -> Self {
        Self {
            person: String::new(),
            program: String::new(),
            instance: String::new(),
            device: String::new(),
        }
    }

    /// IRI of the person.
    #[must_use]
    pub fn person(&self) -> &str {
        &self.person
    }

    /// `AppStream` id of the program; may be empty.
    #[must_use]
    pub fn program(&self) -> &str {
        &self.program
    }

    /// Instance of the program; may be empty.
    #[must_use]
    pub fn instance(&self) -> &str {
        &self.instance
    }

    /// Device key; may be empty.
    #[must_use]
    pub fn device(&self) -> &str {
        &self.device
    }
}
