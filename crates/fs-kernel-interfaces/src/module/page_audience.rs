//! Who may read a page of a form.
//!
//! Pattern: Specification - the audience of a page read is the SAME [`Audience`] object a command has (define once, no second
//! not-for-AI list); this registry only says which read form carries which one. Outside code (the door) passes the [`Context`]
//! and gets yes, or a [`Refusal`]; it never reads the audience and decides for it (Tell, don't ask).

use std::collections::BTreeMap;
use std::sync::Arc;

use fs_kernel_decision::{Decide, Ruling, Why};

use super::{Audience, Context, Declaration, Refusal};

/// Pattern: Registry - the audiences of the read forms of a module, by form key (`name@x.y.z`, as [`PageQuery::form`]).
/// Empty by default: a form that is not listed is open, as page reads always were.
///
/// [`PageQuery::form`]: super::PageQuery::form
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageAudiences {
    /// Shared and absent while empty: the registry sits in every `Declaration`, which sits in futures of the kits.
    by_form: Option<Arc<BTreeMap<String, Audience>>>,
}

impl PageAudiences {
    /// The same registry, with `audience` declared for the read form `form`.
    #[must_use]
    pub fn declaring(mut self, form: &str, audience: Audience) -> Self {
        Arc::make_mut(self.by_form.get_or_insert_with(Arc::default))
            .insert(form.to_owned(), audience);
        self
    }

    /// Whether the sender `who` may read a page of `form`.
    ///
    /// # Errors
    /// `forbidden` 403, with the code of the audience (`ai-not-allowed` for [`Audience::not_ai`]): the form declares an audience
    /// and the sender is not among those it names. A form with no audience declared is open.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn admit(&self, form: &str, who: &Context) -> Result<(), Refusal> {
        let open = Audience::anyone();
        match self
            .by_form
            .as_deref()
            .and_then(|forms| forms.get(form))
            .unwrap_or(&open)
            .decide(who)
        {
            Ruling::Yes(_) => Ok(()),
            Ruling::No(why) => Err(Refusal::forbidden(&why.code().to_string())),
            // An audience only says yes or no; anything else closes.
            _ => Err(Refusal::forbidden("human-only")),
        }
    }
}

impl Declaration {
    /// The same declaration, with `audience` for the page reads of the read form `form` (`name@x.y.z`). Without it a form is open.
    #[must_use]
    pub fn with_page_audience(mut self, form: &str, audience: Audience) -> Self {
        self.pages = self.pages.declaring(form, audience);
        self
    }

    /// The same declaration, the page reads of `form` not for an AI ([`Audience::not_ai`]).
    #[must_use]
    pub fn not_for_ai_on_page(self, form: &str) -> Self {
        self.with_page_audience(form, Audience::not_ai())
    }

    /// The question of the door on a `page` read: may THIS sender read a page of `form`? Tell, don't ask: the door passes the
    /// context and gets yes or a refusal.
    ///
    /// # Errors
    /// `forbidden` 403 (`ai-not-allowed`): the form declares an audience and the sender is not among those it names. A form with
    /// no audience declared is open.
    #[allow(clippy::result_large_err)]
    pub fn admit_page(&self, form: &str, who: &Context) -> Result<(), Refusal> {
        self.pages.admit(form, who)
    }
}
