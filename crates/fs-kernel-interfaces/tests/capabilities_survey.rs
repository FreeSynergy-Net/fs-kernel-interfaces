//! The survey command keys are on the list as stable (0.7.1).
use fs_kernel_interfaces::capabilities::{self, name};

#[test]
fn the_survey_commands_are_on_the_list_as_stable() {
    assert!(capabilities::is_known("surveys"));
    for (constant, key) in [
        (name::SURVEY_CREATE, "surveys.create"),
        (name::SURVEY_UPDATE, "surveys.update"),
        (name::SURVEY_CLASSIFY, "surveys.classify"),
        (name::SURVEY_QUESTION_ADD, "surveys.question.add"),
        (name::SURVEY_QUESTION_UPDATE, "surveys.question.update"),
        (name::SURVEY_QUESTION_MOVE, "surveys.question.move"),
        (name::SURVEY_QUESTION_REMOVE, "surveys.question.remove"),
        (name::SURVEY_LOGIC_SET, "surveys.logic.set"),
        (name::SURVEY_PUBLISH, "surveys.publish"),
        (name::SURVEY_CLOSE, "surveys.close"),
        (name::SURVEY_REOPEN, "surveys.reopen"),
        (name::SURVEY_ARCHIVE, "surveys.archive"),
        (name::SURVEY_DELETE, "surveys.delete"),
        (name::SURVEY_RESTORE, "surveys.restore"),
        (name::SURVEY_PURGE, "surveys.purge"),
        (name::SURVEY_INVITE, "surveys.invite"),
        (name::SURVEY_WIDEN, "surveys.widen"),
        (name::SURVEY_ALLOW_AI, "surveys.allow-ai"),
        (name::SURVEY_RESPONSE_SUBMIT, "surveys.response.submit"),
        (name::SURVEY_RESPONSE_SAVE, "surveys.response.save"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}
