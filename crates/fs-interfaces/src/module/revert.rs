//! The question before a `revert`: may this connection take that change back, given the command that made it?
//!
//! Pattern: Template Method (one fixed step of the wrapper, `fs_rpc::Guarded`); deviation: a free function over
//! [`ModuleCore`] and not a method of it, so no module can override it.

use super::{Context, ModuleCore, Refusal};

/// Pattern: Template Method (one fixed step; see the module doc). The wrapper calls this after the rules allowed
/// [`REVERT_COMMAND`](super::REVERT_COMMAND) and BEFORE [`ModuleCore::revert`]; only `Ok` lets the call through.
/// It finds the command with [`ModuleCore::command_of`] and asks [`Declaration::admit`](super::Declaration::admit):
/// the undo of a command for people only is for a person at their own connection, not for a bot and not for a run.
///
/// What is unknown closes, for everyone, the person included.
///
/// # Errors
/// `unknown-change` 404: the module names no command (`None`, whatever the reason). `not-revertible` 422: the command
/// is not declared any more. `forbidden` 403 (`human-only`). And the refusal of a lookup that failed.
#[allow(clippy::result_large_err)]
pub async fn admit_revert<M: ModuleCore>(
    module: &M,
    cx: &Context,
    change: &str,
) -> Result<(), Refusal> {
    let Some(command) = module.command_of(cx, change).await? else {
        return Err(Refusal::of("unknown-change", 404, "no such change"));
    };
    if module.declared().get(&command).is_none() {
        return Err(Refusal::of(
            "not-revertible",
            422,
            "the command is no longer declared",
        ));
    }
    module.declared().admit(&command, cx).map(|_| ())
}
