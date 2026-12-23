//! The survey command keys are on the list as stable (0.7.1).
use fs_kernel_interfaces::capabilities::{self, name};

#[test]
fn the_survey_commands_are_on_the_list_as_stable() {
    assert!(capabilities::is_known("surveys"));
    for (constant, key) in [
        (name::SURVEY_CREATE, "survey.create"),
        (name::SURVEY_UPDATE, "survey.update"),
        (name::SURVEY_CLASSIFY, "survey.classify"),
        (name::SURVEY_QUESTION_ADD, "survey.question.add"),
        (name::SURVEY_QUESTION_UPDATE, "survey.question.update"),
        (name::SURVEY_QUESTION_MOVE, "survey.question.move"),
        (name::SURVEY_QUESTION_REMOVE, "survey.question.remove"),
        (name::SURVEY_LOGIC_SET, "survey.logic.set"),
        (name::SURVEY_PUBLISH, "survey.publish"),
        (name::SURVEY_CLOSE, "survey.close"),
        (name::SURVEY_REOPEN, "survey.reopen"),
        (name::SURVEY_ARCHIVE, "survey.archive"),
        (name::SURVEY_DELETE, "survey.delete"),
        (name::SURVEY_RESTORE, "survey.restore"),
        (name::SURVEY_PURGE, "survey.purge"),
        (name::SURVEY_INVITE, "survey.invite"),
        (name::SURVEY_WIDEN, "survey.widen"),
        (name::SURVEY_ALLOW_AI, "survey.allow-ai"),
        (name::SURVEY_RESPONSE_SUBMIT, "survey.response.submit"),
        (name::SURVEY_RESPONSE_SAVE, "survey.response.save"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}
