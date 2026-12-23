//! What the rows of `narrowToAi` need.
//!
//! Pattern: Parameter Object - the data of one narrowing setup.
//!
//! Behind the cargo feature `conformance`. It follows the ROWS, not semver: a new row is meant to break every fixture.

/// A service that supports `narrowToAi`: the AI name it accepts and a form the wide seat sees MORE records of than the narrowed
/// (AI) seat. Build it with [`NarrowCase::new`].
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct NarrowCase {
    /// An AI name the service accepts.
    pub name: String,
    /// Another AI name the service would accept as well (a second `narrowToAi` with it is refused on a narrowed client).
    pub other_name: String,
    /// A form (`name@x.y.z`) of which the wide seat sees more records than the narrowed seat.
    pub form: String,
    /// The scope to read it with (empty = all the seat may see).
    pub scope: String,
}

impl NarrowCase {
    /// A case: `name` and `other_name` are accepted AI names, `form` is read with an empty scope.
    #[must_use]
    pub fn new(name: &str, other_name: &str, form: &str) -> Self {
        Self {
            name: name.into(),
            other_name: other_name.into(),
            form: form.into(),
            scope: String::new(),
        }
    }
}
