//! What the rows of the tree cursor need.
//!
//! Pattern: Parameter Object - the data of one tree setup.
//!
//! Behind the cargo feature `conformance`. It follows the ROWS, not semver: a new row is meant to break every fixture.

use fs_kernel_interfaces::formsource_capnp::form_source;

/// A tree whose root has more children than the service gives at once, asked with "everything". Build it with
/// [`TreeCase::new`].
#[derive(Clone)]
#[non_exhaustive]
pub struct TreeCase {
    /// The kind of the root.
    pub kind: String,
    /// The root whose node carries `more`.
    pub root: String,
    /// Another root of the same kind the owner may see.
    pub other_root: String,
    /// The form the tree is for (`name@x.y.z`).
    pub form: String,
    /// The second asker: may see `root` too. The owner is [`crate::FormSourceFixture::client`].
    pub asker: form_source::Client,
}

impl TreeCase {
    /// A case for the tree of `root` (a `kind`) in `form`.
    #[must_use]
    pub fn new(
        form: &str,
        kind: &str,
        root: &str,
        other_root: &str,
        asker: form_source::Client,
    ) -> Self {
        Self {
            kind: kind.into(),
            root: root.into(),
            other_root: other_root.into(),
            form: form.into(),
            asker,
        }
    }
}
