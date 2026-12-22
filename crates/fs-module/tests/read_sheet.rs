//! The kit rows of `read_sheet`: a sheet reads into the typed `Sheet`, a broken one is refused with a code, and (when a corpus is given) every shipped sheet agrees with the `commands.json` generated from it.

use fs_kernel_module::{read_commands, read_kinds, read_sheet};
use std::path::Path;

const KINDS: &str = include_str!("sheets/kinds.toml");

fn refused(text: &str) -> &'static str {
    read_sheet(text)
        .expect_err("the sheet must be refused")
        .code
}

#[test]
fn a_sheet_reads_into_its_typed_parts() {
    let sheet = read_sheet(KINDS).expect("reads");
    assert_eq!(sheet.module.as_str(), "shelf");
    assert_eq!(sheet.contract_version.to_string(), "0.1.0");
    assert_eq!(sheet.commands.len(), 1);
    assert_eq!(sheet.requires.len(), 2);
    assert!(sheet.requires[0].required);
    assert_eq!(sheet.requires[1].at_least, None);
    assert_eq!(
        sheet.requires[0].at_least.expect("says").to_string(),
        "0.7.0"
    );
    assert_eq!(sheet.form_source_level, Some(1));
    assert_eq!(
        sheet
            .rights
            .as_ref()
            .map(fs_kernel_module::RightsName::as_str),
        Some("owner-only")
    );
    assert!(sheet.owner_optional);
    assert_eq!(sheet.host.expect("says").to_string(), ">= 0.2");
    assert_eq!(sheet.runs_with.len(), 1);
    assert_eq!(sheet.parents[0].module.as_str(), "person");
    let book = &sheet.kinds[0];
    assert_eq!(book.declared.kind.to_string(), "book");
    assert_eq!(book.declared.owned.len(), 1);
    assert_eq!(book.declared.rules.len(), 1);
    assert_eq!(book.old_keys[0].key.to_string(), "shelf.add");
    let resolved = book.resolved.as_ref().expect("says extends");
    assert_eq!(resolved.standard.to_string(), "https://schema.org/Book");
    assert!(resolved.fields.iter().any(|f| f.name.as_str() == "title"));
}

#[test]
fn a_kind_without_extends_and_field_is_not_resolved() {
    let text = KINDS
        .replace("extends = [\"Object\"]\n", "")
        .replace("field = [", "x = [");
    // the unknown `x` is refused first; a plain kind row is read as it stands
    assert_eq!(refused(&text), "sheet-unknown-field");
    let plain = "module = \"m\"\ncontract = \"m\"\ncontract_version = \"0.1.0\"\ncommands = []\n[[kinds]]\nkind = \"k\"\n";
    let sheet = read_sheet(plain).expect("reads");
    assert!(sheet.kinds[0].resolved.is_none());
}

#[test]
fn a_broken_sheet_is_refused_with_a_code() {
    assert_eq!(refused("module = ["), "sheet-toml");
    assert_eq!(
        refused(&KINDS.replace("rights = ", "righs = ")),
        "sheet-unknown-field"
    );
    assert_eq!(
        refused(&KINDS.replace("contract_version = \"0.1.0\"", "contract_version = \"1\"")),
        "sheet-wrong-form"
    );
    assert_eq!(
        refused(&KINDS.replace("module = \"shelf\"\n", "")),
        "sheet-missing-field"
    );
    assert_eq!(
        refused(&KINDS.replace(
            "basic = \"reference\", target = \"Page\", multiple",
            "basic = \"text\", multiple"
        )),
        "sheet-owned-not-reference"
    );
    assert_eq!(
        refused(&KINDS.replace(
            "runs_with = [\"api-key\"]",
            "runs_with = [\"api-key\", \"api-key\"]"
        )),
        "sheet-vault"
    );
    assert_eq!(
        refused(&KINDS.replace(
            "basic = \"measure\", dimension",
            "basic = \"text\", dimension"
        )),
        "sheet-kind"
    );
    assert_eq!(
        refused(&KINDS.replace("form_source_level = 1", "form_source_level = 0")),
        "sheet-form-source-level"
    );
    assert_eq!(
        refused(&KINDS.replace("at_least = \"0.7.0\"", "at_least = \"0.7\"")),
        "sheet-requires"
    );
}

#[test]
fn two_flags_that_exclude_each_other_are_refused() {
    let text = KINDS.replace(
        "access = \"read\"\n",
        "access = \"read\"\nhuman_only = true\nseat_only = true\n",
    );
    assert_eq!(refused(&text), "sheet-flags-exclude");
}

#[test]
fn a_missing_or_malformed_header_word_is_refused_never_read_as_empty() {
    assert_eq!(
        refused(&KINDS.replace("contract = \"shelf\"\n", "")),
        "sheet-missing-field"
    );
    assert_eq!(
        refused(&KINDS.replace("module = \"shelf\"", "module = \"Shelf!\"")),
        "sheet-name"
    );
    assert_eq!(
        refused(&KINDS.replace("digest = \"sha256-abc\"", "digest = \"a b\"")),
        "sheet-name"
    );
    assert_eq!(
        refused(&KINDS.replace("rights = \"owner-only\"", "rights = \"Owner Only\"")),
        "sheet-name"
    );
}

#[test]
fn a_command_and_an_old_key_stand_once() {
    let twice = format!(
        "{KINDS}\n[[commands]]\ncapability = \"book.scale\"\nobject = \"Book\"\nactivity = \"Read\"\n"
    );
    assert_eq!(refused(&twice), "sheet-duplicate");
    let key = KINDS.replace("old_keys = [{ word = \"create\", key = \"shelf.add\" }]", "old_keys = [{ word = \"create\", key = \"shelf.add\" }, { word = \"update\", key = \"shelf.add\" }]");
    assert_eq!(refused(&key), "sheet-duplicate");
}

#[test]
fn the_set_dependent_checks_refuse_what_the_sets_do_not_say() {
    let absent = "absent = [{ function = \"search\", reason = \"book.absent.search\" }]";
    assert_eq!(
        refused(&KINDS.replace(
            absent,
            "absent = [{ function = \"nonsense\", reason = \"r\" }]"
        )),
        "sheet-absent-unknown"
    );
    assert_eq!(refused(&KINDS.replace(absent, "absent = [{ function = \"search\", reason = \"r\" }, { function = \"get\", reason = \"r\" }]").replace("[[commands]]\ncapability = \"book.scale\"", "[[commands]]\ncapability = \"book.get\"")), "sheet-absent-both");
    assert_eq!(
        refused(&KINDS.replace(
            "{ set = \"records\", version = 1 }",
            "{ set = \"records\", version = 99 }"
        )),
        "sheet-set-version-unknown"
    );
    assert_eq!(
        refused(&KINDS.replace(
            "{ set = \"records\", version = 1 }",
            "{ set = \"nosuch\", version = 1 }"
        )),
        "sheet-set-unknown"
    );
    let old = "old_keys = [{ word = \"create\", key = \"shelf.add\" }]";
    assert_eq!(
        refused(&KINDS.replace(
            old,
            "old_keys = [{ word = \"search\", key = \"shelf.find\" }]"
        )),
        "sheet-old-key-word"
    );
    assert_eq!(
        refused(&KINDS.replace(
            old,
            "old_keys = [{ word = \"create\", key = \"book.update\" }]"
        )),
        "sheet-old-key-primary"
    );
    assert_eq!(
        refused(&KINDS.replace(
            old,
            "old_keys = [{ word = \"create\", key = \"book.scale\" }]"
        )),
        "sheet-old-key-primary"
    );
}

#[test]
fn the_ceilings_pass_just_under_and_refuse_one_over() {
    use fs_kernel_module::{
        SHEET_BYTES_MAX, SHEET_COMMANDS_MAX, SHEET_DEPTH_MAX, SHEET_EXTENDS_MAX, SHEET_FIELDS_MAX,
        SHEET_KINDS_MAX,
    };
    let head = "module = \"m\"\ncontract = \"m\"\ncontract_version = \"0.1.0\"\ncommands = []\n";
    let big = |text: &str| read_sheet(text).err().map(|p| p.code) == Some("sheet-too-large");
    // bytes: checked before the parse, so even text that is no TOML says too-large
    assert!(big(&"\u{1}".repeat(SHEET_BYTES_MAX + 1)));
    assert!(!big(&"\u{1}".repeat(SHEET_BYTES_MAX)));
    let nest = |n: usize| format!("{head}x = {}{}\n", "[".repeat(n), "]".repeat(n));
    assert!(!big(&nest(SHEET_DEPTH_MAX)));
    assert!(big(&nest(SHEET_DEPTH_MAX + 1)));
    // brackets inside a string or a comment do not count
    assert!(!big(&format!(
        "{head}x = \"{}\"\n# {}\n",
        "[".repeat(100),
        "{".repeat(100)
    )));
    let rows = |key: &str, n: usize| {
        format!(
            "module = \"m\"\ncontract = \"m\"\ncontract_version = \"0.1.0\"\n{}",
            format!("[[{key}]]\n").repeat(n)
        )
    };
    assert!(!big(&rows("commands", SHEET_COMMANDS_MAX)));
    assert!(big(&rows("commands", SHEET_COMMANDS_MAX + 1)));
    let kinds = |n: usize| format!("{head}{}", "[[kinds]]\nkind = \"k\"\n".repeat(n));
    assert!(!big(&kinds(SHEET_KINDS_MAX)));
    assert!(big(&kinds(SHEET_KINDS_MAX + 1)));
    let fields = |n: usize| {
        format!(
            "{head}[[kinds]]\nkind = \"k\"\nfield = [{}]\n",
            "{ name = \"a\" },".repeat(n)
        )
    };
    assert!(!big(&fields(SHEET_FIELDS_MAX)));
    assert!(big(&fields(SHEET_FIELDS_MAX + 1)));
    let extends = |n: usize| {
        format!(
            "{head}[[kinds]]\nkind = \"k\"\nextends = [{}]\n",
            "\"Object\",".repeat(n)
        )
    };
    assert!(!big(&extends(SHEET_EXTENDS_MAX)));
    assert!(big(&extends(SHEET_EXTENDS_MAX + 1)));
}

#[test]
fn a_toml_error_says_line_and_column_never_a_value() {
    let secret = "hunter2-SECRET-value";
    let broken = format!("module = \"m\"\napi_key = \"{secret}\" oops\n");
    let problem = read_sheet(&broken).expect_err("broken");
    assert_eq!(problem.code, "sheet-toml");
    assert!(problem.about.contains("line 2"), "{}", problem.about);
    for shown in [problem.to_string(), format!("{problem:?}")] {
        assert!(
            !shown.contains(secret) && !shown.contains("api_key"),
            "{shown}"
        );
    }
}

/// Not run by default (it says so as `ignored`; CI runs it with `--ignored` once the corpus step exists, CHECKLIST S3). Every `commands.toml` below `FS_SHEET_CORPUS` (`<dir>/<module>/commands.toml`, with the generated `catalog/commands.json` beside it) reads, and the typed sheet agrees with what the JSON readers say of the generated file (the parity row, until the JSON readers are retired).
#[test]
#[ignore = "needs FS_SHEET_CORPUS (a folder of shipped sheets with their generated commands.json); run with --ignored"]
fn the_corpus_reads_and_agrees_with_the_generated_json() {
    let dir = std::env::var_os("FS_SHEET_CORPUS").expect("FS_SHEET_CORPUS names the corpus folder");
    let mut seen = 0;
    for entry in std::fs::read_dir(Path::new(&dir))
        .expect("corpus folder")
        .flatten()
    {
        let folder = entry.path();
        let Ok(source) = std::fs::read_to_string(folder.join("commands.toml")) else {
            continue;
        };
        let name = folder.display().to_string();
        let sheet = read_sheet(&source).unwrap_or_else(|p| panic!("{name}: {p}"));
        let json =
            std::fs::read_to_string(folder.join("catalog/commands.json")).expect("generated json");
        let commands = read_commands(&json, |_| fs_kernel_module::CommandKind::default())
            .expect("json commands");
        assert_eq!(
            format!("{:?}", sheet.commands),
            format!("{commands:?}"),
            "{name}: commands"
        );
        let kinds = read_kinds(&json).expect("json kinds");
        assert_eq!(
            format!("{:?}", sheet.declared_kinds()),
            format!("{kinds:?}"),
            "{name}: kinds"
        );
        assert_eq!(
            fs_kernel_module::read_rights(&json).expect("rights"),
            sheet.rights.as_ref().map(ToString::to_string),
            "{name}: rights"
        );
        let tree: serde_json::Value = serde_json::from_str(&json).expect("json");
        for (kind, entry) in sheet
            .kinds
            .iter()
            .zip(tree["kinds"].as_array().into_iter().flatten())
        {
            let Some(done) = &kind.resolved else { continue };
            assert_eq!(
                entry["standard"],
                done.standard.to_string(),
                "{name}: standard"
            );
            assert_eq!(entry["label"], done.label.to_string(), "{name}: label");
            let fields: Vec<&str> = entry["fields"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|f| f["name"].as_str())
                .collect();
            let own: Vec<&str> = done.fields.iter().map(|f| f.name.as_str()).collect();
            assert_eq!(fields, own, "{name}: resolved fields");
            let basics: Vec<&str> = entry["fields"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|f| f["basic"].as_str())
                .collect();
            let own: Vec<&str> = done.fields.iter().map(|f| f.basic.word()).collect();
            assert_eq!(basics, own, "{name}: resolved basic words");
        }
        seen += 1;
    }
    assert!(seen > 0, "the corpus folder holds no sheet");
}
