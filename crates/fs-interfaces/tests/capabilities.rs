//! The capability list (ADR 0068): one file, read here; the names are well formed, unique and the constants are on it.
use fs_kernel_interfaces::capabilities::{self, name};

#[test]
fn the_list_is_well_formed_and_unique() {
    let all: Vec<_> = capabilities::all().collect();
    assert!(all.len() >= 20);
    let mut seen = std::collections::BTreeSet::new();
    for c in &all {
        assert!(capabilities::is_well_formed(c.name), "{}", c.name);
        assert!(!c.description.is_empty(), "{} has no description", c.name);
        assert!(!c.display_name.is_empty(), "{} has no display name", c.name);
        assert!(seen.insert(c.name), "{} twice", c.name);
    }
}

#[test]
fn constants_are_on_the_list() {
    for n in [
        name::PEOPLE_PERSONS,
        name::PEOPLE_USERS,
        name::GROUPS,
        name::COMMENTS,
        name::DEPENDENCY_EVALUATE,
        name::BOARD_OPEN,
        name::BOARD_CREATE,
        name::COLUMN_CREATE,
        name::COLUMN_LIMIT,
        name::CARD_MOVE,
        name::STORAGE_PROVIDER,
        name::IDENTITY_OIDC,
        name::IDENTITY_ACCOUNTS,
        name::IDENTITY_LDAP,
        name::IDENTITY_SCIM,
        name::IDENTITY_PAM,
        name::IDENTITY_RADIUS,
        name::IDENTITY_OAUTH2,
        name::IDENTITY_SSH_KEYS,
        name::IDENTITY_PASSKEYS,
        name::GATEWAY_REVERSE_PROXY,
        name::MESSAGES_MATRIX,
        name::MESSAGES_MATRIX_OIDC_SERVER,
    ] {
        assert!(capabilities::is_known(n), "{n}");
    }
    assert!(!capabilities::is_known("people.persons.x"));
    assert!(!capabilities::is_well_formed("People"));
    assert!(!capabilities::is_well_formed("a..b"));
    assert!(!capabilities::is_well_formed(""));
}

#[test]
fn every_line_of_the_file_is_read() {
    let lines = capabilities::SOURCE
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .count();
    assert_eq!(
        lines,
        capabilities::all().count(),
        "a line has the wrong form"
    );
}

#[test]
fn display_names_pair_with_the_schema_keys_and_planned_is_marked() {
    assert_eq!(capabilities::display_name("whiteboard"), Some("Boards"));
    assert_eq!(capabilities::display_name("surveys"), Some("Forms"));
    assert_eq!(capabilities::display_name("messenger"), Some("Messages"));
    assert_eq!(capabilities::display_name("boards"), None);
    assert!(capabilities::is_planned(name::STORAGE_PROVIDER));
    assert!(capabilities::is_known(name::STORAGE_PROVIDER));
    for n in [
        name::IDENTITY_OAUTH2,
        name::IDENTITY_SSH_KEYS,
        name::IDENTITY_PASSKEYS,
        name::GATEWAY_REVERSE_PROXY,
        name::MESSAGES_MATRIX,
        name::MESSAGES_MATRIX_OIDC_SERVER,
    ] {
        assert!(capabilities::is_planned(n), "{n}");
    }
    assert_eq!(
        capabilities::display_name(name::IDENTITY_OAUTH2),
        Some("OAuth 2.0")
    );
    assert!(!capabilities::is_planned(name::COMMENTS));
    assert!(!capabilities::is_planned("nonsense"));
}

#[test]
fn me_create_is_on_the_list_as_stable() {
    assert_eq!(name::ME_CREATE, "me.create");
    assert!(capabilities::is_known(name::ME_CREATE));
    assert!(!capabilities::is_planned(name::ME_CREATE));
    assert!(capabilities::is_well_formed(name::ME_CREATE));
    // `me` is no topic key of its own: only the one command key is on the list.
    assert!(!capabilities::is_known("me"));
}

#[test]
fn the_person_crud_commands_are_on_the_list_as_stable() {
    for (constant, key) in [
        (name::PERSON_PROFILE_CREATE, "person.profile.create"),
        (name::PERSON_UPDATE, "person.update"),
        (name::PERSON_DELETE, "person.delete"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
    // only the three keys are on the list, not a made-up fourth
    assert!(!capabilities::is_known("person.profile.delete"));
    // `task.edit` was on the list already (the planning module names it, nothing to append)
    assert!(capabilities::is_known("task.edit"));
}

#[test]
fn the_event_commands_are_on_the_list_as_stable() {
    for (constant, key) in [
        (name::EVENT_CREATE, "event.create"),
        (name::EVENT_UPDATE, "event.update"),
        (name::EVENT_DELETE, "event.delete"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
    // `event` is no topic (the topic is `events`), and there is no fourth key
    assert!(!capabilities::is_known("event"));
    assert!(!capabilities::is_known("event.restore"));
}

#[test]
fn the_event_reads_are_stable_and_the_calendar_commands_planned() {
    for (constant, key) in [
        (name::EVENT_GET, "event.get"),
        (name::EVENT_LIST, "event.list"),
        (name::EVENT_SEARCH, "event.search"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
    for (constant, key) in [
        (name::CALENDAR_CREATE, "calendar.create"),
        (name::CALENDAR_LIST, "calendar.list"),
        (name::CALENDAR_RENAME, "calendar.rename"),
        (name::CALENDAR_DELETE, "calendar.delete"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
    assert!(!capabilities::is_known("calendar"));
}

#[test]
fn the_board_commands_are_on_the_list_create_stable_rename_delete_planned() {
    assert_eq!(name::BOARD_CREATE, "board.create");
    assert!(capabilities::is_known("board.create"));
    assert!(!capabilities::is_planned("board.create"));
    // `Boards` in tasks.capnp has no rename/delete method yet: planned, not stable.
    for (constant, key) in [
        (name::BOARD_RENAME, "board.rename"),
        (name::BOARD_DELETE, "board.delete"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}

#[test]
fn the_people_reads_are_on_the_list_as_stable() {
    for key in ["people.get", "people.list", "people.search"] {
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
    }
}

#[test]
fn the_group_commands_are_on_the_list_as_stable() {
    for (constant, key) in [
        (name::GROUP_CREATE, "group.create"),
        (name::GROUP_UPDATE, "group.update"),
        (name::GROUP_DELETE, "group.delete"),
        (name::GROUP_RESTORE, "group.restore"),
        (name::GROUP_MEMBER_ADD, "group.member.add"),
        (name::GROUP_MEMBER_ROLE, "group.member.role"),
        (name::GROUP_MEMBER_REMOVE, "group.member.remove"),
        (name::GROUP_MEMBER_LIST, "group.member.list"),
        (name::GROUP_GET, "group.get"),
        (name::GROUP_LIST, "group.list"),
        (name::GROUP_SEARCH, "group.search"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}

#[test]
fn the_nesting_invitation_and_tree_commands_are_on_the_list_as_stable() {
    for (constant, key) in [
        (name::INVITATION_SEND, "invitation.send"),
        (name::INVITATION_LIST, "invitation.list"),
        (name::INVITATION_MINE, "invitation.mine"),
        (name::INVITATION_ANSWER, "invitation.answer"),
        (name::INVITATION_REVOKE, "invitation.revoke"),
        (name::NESTING_REQUEST, "nesting.request"),
        (name::NESTING_EFFECT, "nesting.effect"),
        (name::NESTING_LIST, "nesting.list"),
        (name::NESTING_REQUESTS, "nesting.requests"),
        (name::NESTING_ANSWER, "nesting.answer"),
        (name::NESTING_WITHDRAW, "nesting.withdraw"),
        (name::NESTING_MODE, "nesting.mode"),
        (name::NESTING_REMOVE, "nesting.remove"),
        (name::GROUP_ANCESTORS, "group.ancestors"),
        (name::GROUP_DESCENDANTS, "group.descendants"),
        (name::MEMBER_EFFECTIVE, "member.effective"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}

#[test]
fn the_files_commands_are_on_the_list_as_stable() {
    for (constant, key) in [
        (name::FILES_LIST, "files.list"),
        (name::FILES_GET, "files.get"),
        (name::FILES_FOLDER_CREATE, "files.folder.create"),
        (name::FILES_RENAME, "files.rename"),
        (name::FILES_MOVE, "files.move"),
        (name::FILES_TRASH, "files.trash"),
        (name::FILES_RESTORE, "files.restore"),
        (name::FILES_DELETE, "files.delete"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}

#[test]
fn the_document_commands_are_on_the_list_as_stable() {
    assert!(capabilities::is_known("document"));
    for (constant, key) in [
        (name::DOCUMENT_LIST, "document.list"),
        (name::DOCUMENT_GET, "document.get"),
        (name::DOCUMENT_CREATE, "document.create"),
        (name::DOCUMENT_EDIT, "document.edit"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}

#[test]
fn the_actor_kind_change_is_on_the_list_as_stable() {
    assert_eq!(name::ACTOR_KIND_CHANGE, "actor.kind.change");
    assert!(capabilities::is_known("actor.kind.change"));
    assert!(!capabilities::is_planned("actor.kind.change"));
    assert!(capabilities::is_well_formed("actor.kind.change"));
}

#[test]
fn the_names_read_keys_are_on_the_list() {
    for (constant, key) in [
        (name::PEOPLE_NAMES_GET, "people.names.get"),
        (name::PEOPLE_NAMES_FIND, "people.names.find"),
    ] {
        assert_eq!(constant, key);
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}

#[test]
fn the_ai_actor_keys_are_on_the_list_as_stable() {
    for key in [
        "person.ai.create",
        "person.ai.rename",
        "person.ai.set-transport",
        "person.ai.set-model",
        "person.ai.set-role",
    ] {
        assert!(capabilities::is_known(key), "{key}");
        assert!(!capabilities::is_planned(key), "{key}");
        assert!(capabilities::is_well_formed(key), "{key}");
    }
}
