//! The call trail of a command: which workflows are already running above it.
//!
//! Pattern: Call Stack as a value (loop detection as in HTTP 508 / `Via`) - the trail travels WITH the command across processes, so the
//! guard works in both link modes. Deviation: two rules, not one: the same workflow with the same input is refused at once (a certain
//! endless loop); a different input is recursion and allowed up to a depth the caller sets (a setting, not a constant).

use crate::module::Refusal;

/// One running workflow above the command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Frame {
    /// The workflow (its key).
    pub workflow: String,
    /// The fingerprint of its input (hex of the hash over the canonical bytes); equal input = equal text.
    pub input: String,
}

impl Frame {
    /// The workflow `workflow` running with the input fingerprint `input`.
    #[must_use]
    pub fn new(workflow: &str, input: &str) -> Self {
        Self {
            workflow: workflow.into(),
            input: input.into(),
        }
    }
}

/// Pattern: Call Stack as a value - the workflows above a command, outermost first. Empty = sent by a person or program directly.
///
/// Honest limit: this is a guard against MISTAKES, not against an attacker. A caller that wants to loop can send an empty trail;
/// what stops that is the budget of the run (steps and time, a setting of the runner), never this type.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trail {
    frames: Vec<Frame>,
}

impl Trail {
    /// The frames, outermost first.
    #[must_use]
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// A trail read from the wire.
    #[must_use]
    pub fn from_frames(frames: Vec<Frame>) -> Self {
        Self { frames }
    }

    /// The trail one level deeper. The runner calls this BEFORE it starts a workflow and sends the result with every step.
    ///
    /// # Errors
    /// `loop` 508: `frame` is already in the trail (same workflow, same input), or the trail is `limit` deep.
    #[allow(clippy::result_large_err)] // `Refusal` is the one refusal type of the contract
    pub fn enter(&self, frame: Frame, limit: usize) -> Result<Self, Refusal> {
        if self.frames.contains(&frame) {
            return Err(looped("same-call"));
        }
        if self.frames.len() >= limit {
            return Err(looped("too-deep"));
        }
        let mut frames = self.frames.clone();
        frames.push(frame);
        Ok(Self { frames })
    }
}

fn looped(detail: &str) -> Refusal {
    Refusal {
        kind: "loop".into(),
        status: 508,
        detail: detail.into(),
        conflict: None,
    }
}
