//! The command keys of the survey module (own file, like `table.rs`). Re-exported as `capabilities::name::SURVEY_*`.
//! Pattern: Registry – fixed names of one module, listed beside the one capability list.

/// New survey.
pub const SURVEY_CREATE: &str = "survey.create";
/// Change the survey.
pub const SURVEY_UPDATE: &str = "survey.update";
/// Put the survey in categories.
pub const SURVEY_CLASSIFY: &str = "survey.classify";
/// Add a question.
pub const SURVEY_QUESTION_ADD: &str = "survey.question.add";
/// Change a question.
pub const SURVEY_QUESTION_UPDATE: &str = "survey.question.update";
/// Move a question.
pub const SURVEY_QUESTION_MOVE: &str = "survey.question.move";
/// Remove a question.
pub const SURVEY_QUESTION_REMOVE: &str = "survey.question.remove";
/// Set the condition of a question.
pub const SURVEY_LOGIC_SET: &str = "survey.logic.set";
/// Open the survey for answers.
pub const SURVEY_PUBLISH: &str = "survey.publish";
/// Close the survey.
pub const SURVEY_CLOSE: &str = "survey.close";
/// Open the survey again.
pub const SURVEY_REOPEN: &str = "survey.reopen";
/// Archive the survey.
pub const SURVEY_ARCHIVE: &str = "survey.archive";
/// Delete the survey.
pub const SURVEY_DELETE: &str = "survey.delete";
/// Bring the survey back.
pub const SURVEY_RESTORE: &str = "survey.restore";
/// Delete the survey for good.
pub const SURVEY_PURGE: &str = "survey.purge";
/// Invite people.
pub const SURVEY_INVITE: &str = "survey.invite";
/// Widen the electorate.
pub const SURVEY_WIDEN: &str = "survey.widen";
/// Allow AIs to answer.
pub const SURVEY_ALLOW_AI: &str = "survey.allow-ai";
/// Send the answers.
pub const SURVEY_RESPONSE_SUBMIT: &str = "survey.response.submit";
/// Save a draft answer.
pub const SURVEY_RESPONSE_SAVE: &str = "survey.response.save";
