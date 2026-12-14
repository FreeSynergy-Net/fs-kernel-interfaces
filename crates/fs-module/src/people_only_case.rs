//! What the rows of "the undo of a people-only command" need.
//!
//! Pattern: Parameter Object - the data of one setup with two seats; the module's `command_of` comes in behind a boxed
//! function (Adapter), because the rows are not generic over the module.

use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use fs_kernel_interfaces::formsource_capnp::form_source;
use fs_kernel_interfaces::module::{Context, ModuleCore, Refusal};

use crate::Sample;

type Answer = Pin<Box<dyn Future<Output = Result<Option<String>, Refusal>>>>;

/// A change a person made with a command declared `human_only`, one with a command that is not, a seat that is not
/// that person, and the module's own `command_of`. Build it with [`PeopleOnlyCase::new`].
#[derive(Clone)]
#[non_exhaustive]
pub struct PeopleOnlyCase {
    /// A valid call of a command declared `human_only` that changes ONE record; it is sent on
    /// [`crate::FormSourceFixture::client`], which must be a person at their own connection.
    pub sample: Sample,
    /// The positive control: a valid call of a command NOT declared `human_only` that changes ONE record, also sent by
    /// the person. `other` MUST be able to take that change back (row HR0); else its refusal in HR1 proves nothing.
    pub open: Sample,
    /// A connection to the SAME module whose seat is NOT a person at their own connection (a bot, or a run a person
    /// started) and that the module's rules otherwise ALLOW to take changes back - so a refusal can only come from the
    /// command being for people only.
    pub other: form_source::Client,
    /// The context of the person, as `command_of` is asked with it (rows HR4, HR5).
    pub person: Context,
    /// A context that may NOT read the change of `sample` (row HR6); `None` = the module shows every change to everyone.
    pub stranger: Option<Context>,
    lookup: Rc<dyn Fn(Context, String) -> Answer>,
}

impl PeopleOnlyCase {
    /// The case of `sample`, with `open` as the control and `other` as the seat that must be refused. `module` is the
    /// module behind [`crate::FormSourceFixture::client`] (the same change record), `person` that person's context.
    #[must_use]
    pub fn new<M: ModuleCore>(
        sample: Sample,
        open: Sample,
        other: form_source::Client,
        module: Rc<M>,
        person: Context,
    ) -> Self {
        let lookup = move |cx: Context, change: String| -> Answer {
            let module = Rc::clone(&module);
            Box::pin(async move { module.command_of(&cx, &change).await })
        };
        Self {
            sample,
            open,
            other,
            person,
            stranger: None,
            lookup: Rc::new(lookup),
        }
    }

    /// The same case with a context that may not read the change of `sample`.
    #[must_use]
    pub fn with_stranger(mut self, stranger: Context) -> Self {
        self.stranger = Some(stranger);
        self
    }

    /// The module's `command_of(cx, change)`.
    pub(crate) fn command_of(&self, cx: &Context, change: &str) -> Answer {
        (self.lookup)(cx.clone(), change.to_owned())
    }
}
