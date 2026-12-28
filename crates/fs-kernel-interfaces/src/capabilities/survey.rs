//! The command keys of the survey module (own file, like `table.rs`). Re-exported as `capabilities::name::SURVEY_*`.
//! Pattern: Registry – fixed names of one module, listed beside the one capability list.

/// New survey.
pub const SURVEY_CREATE: &str = "surveys.create";
/// Change the survey.
pub const SURVEY_UPDATE: &str = "surveys.update";
/// Put the survey in categories.
pub const SURVEY_CLASSIFY: &str = "surveys.classify";
/// Add a question.
pub const SURVEY_QUESTION_ADD: &str = "surveys.question.add";
/// Change a question.
pub const SURVEY_QUESTION_UPDATE: &str = "surveys.question.update";
/// Move a question.
pub const SURVEY_QUESTION_MOVE: &str = "surveys.question.move";
/// Remove a question.
pub const SURVEY_QUESTION_REMOVE: &str = "surveys.question.remove";
/// Set the condition of a question.
pub const SURVEY_LOGIC_SET: &str = "surveys.logic.set";
/// Open the survey for answers.
pub const SURVEY_PUBLISH: &str = "surveys.publish";
/// Close the survey.
pub const SURVEY_CLOSE: &str = "surveys.close";
/// Open the survey again.
pub const SURVEY_REOPEN: &str = "surveys.reopen";
/// Archive the survey.
pub const SURVEY_ARCHIVE: &str = "surveys.archive";
/// Delete the survey.
pub const SURVEY_DELETE: &str = "surveys.delete";
/// Bring the survey back.
pub const SURVEY_RESTORE: &str = "surveys.restore";
/// Delete the survey for good.
pub const SURVEY_PURGE: &str = "surveys.purge";
/// Invite people.
pub const SURVEY_INVITE: &str = "surveys.invite";
/// Widen the electorate.
pub const SURVEY_WIDEN: &str = "surveys.widen";
/// Allow AIs to answer.
pub const SURVEY_ALLOW_AI: &str = "surveys.allow-ai";
/// Send the answers.
pub const SURVEY_RESPONSE_SUBMIT: &str = "surveys.response.submit";
/// Save a draft answer.
pub const SURVEY_RESPONSE_SAVE: &str = "surveys.response.save";
