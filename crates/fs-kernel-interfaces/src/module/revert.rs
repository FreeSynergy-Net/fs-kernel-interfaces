//! The question before a `revert`: may this connection take that change back, given the command that made it?
//!
//! Pattern: Capability token (Typestate) - [`ModuleCore::revert`] takes a [`ClearedRevert`], and only
//! [`admit_revert`] makes one, so no caller can leave the question out. Deviation: the token is not bound to the
//! module that was asked; a wrapper or a delegating module hands it on to the module behind it.

use super::{Context, ModuleCore, Refusal};
use crate::module::kinds;

/// Pattern: Capability token (Typestate, see the module doc) - the go-ahead of [`admit_revert`] for ONE change on ONE
/// connection; [`ModuleCore::revert`] consumes it and reads both from here, so a go-ahead for one change never takes
/// back another one, and a person's go-ahead never serves a bot. Not to be confused with
/// [`object::Cleared`](crate::object::Cleared), the go-ahead for a stamped command.
///
/// No `Clone`, no `Default`, no constructor, private fields. It cannot be written down outside this crate:
///
/// ```compile_fail,E0451
/// use fs_kernel_interfaces::module::{ClearedRevert, Context};
///
/// fn forged<'a>(cx: &'a Context, change: &'a str) -> ClearedRevert<'a> {
///     ClearedRevert {
///         cx,
///         change,
///         command: String::new(),
///     }
/// }
/// ```
#[derive(Debug)]
#[must_use = "a go-ahead does nothing until `ModuleCore::revert` takes it"]
pub struct ClearedRevert<'a> {
    cx: &'a Context,
    change: &'a str,
    command: String,
}

impl<'a> ClearedRevert<'a> {
    /// The context of the connection that was cleared.
    #[must_use]
    pub fn cx(&self) -> &'a Context {
        self.cx
    }

    /// The change that was cleared.
    #[must_use]
    pub fn change(&self) -> &'a str {
        self.change
    }

    /// The key of the command that made the change, as [`ModuleCore::command_of`] named it.
    #[must_use]
    pub fn command(&self) -> &str {
        &self.command
    }
}

/// Pattern: Template Method (one fixed step of the wrapper, `fs_rpc::Guarded`); deviation: a free function over
/// [`ModuleCore`] and not a method of it, so no module can override it. The wrapper calls this after the rules allowed
/// [`REVERT_COMMAND`](super::REVERT_COMMAND); the [`ClearedRevert`] it returns is the only way to
/// [`ModuleCore::revert`]. It finds the command with [`ModuleCore::command_of`] and asks
/// [`Declaration::admit`](super::Declaration::admit): the undo of a command for people only is for a person at their
/// own connection, not for a bot and not for a run.
///
/// What is unknown closes, for everyone, the person included.
///
/// # Errors
/// `unknown-change` 404: the module names no command (`None`, whatever the reason). `not-revertible` 422: the command
/// is not declared any more. `forbidden` 403 (`human-only`). And the refusal of a lookup that failed.
#[allow(clippy::result_large_err)]
pub async fn admit_revert<'a, M: ModuleCore>(
    module: &M,
    cx: &'a Context,
    change: &'a str,
) -> Result<ClearedRevert<'a>, Refusal> {
    let Some(command) = module.command_of(cx, change).await? else {
        return Err(Refusal::saying(&kinds::UNKNOWN_CHANGE, "no such change"));
    };
    if module.declared().get(&command).is_none() {
        return Err(Refusal::saying(
            &kinds::NOT_REVERTIBLE,
            "the command is no longer declared",
        ));
    }
    module.declared().admit(&command, cx)?;
    Ok(ClearedRevert {
        cx,
        change,
        command,
    })
}
