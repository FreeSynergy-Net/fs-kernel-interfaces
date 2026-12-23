//! The kit rows of `read_sheet` for a sheet from an untrusted package: the ceilings and what a refusal never says.

use fs_kernel_module::read_sheet;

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

#[test]
fn a_dotted_key_or_header_nests_without_brackets_and_is_bounded() {
    use fs_kernel_module::SHEET_DEPTH_MAX;
    let head = "module = \"m\"\ncontract = \"m\"\ncontract_version = \"0.1.0\"\ncommands = []\n";
    let big = |text: &str| read_sheet(text).err().map(|p| p.code) == Some("sheet-too-large");
    let path = |n: usize| vec!["a"; n].join(".");
    // 100k segments are refused before the recursive walks run (and a future toml bound would answer too)
    assert!(big(&format!("{head}{} = 1\n", path(100_000))));
    assert!(big(&format!("{head}[{}]\n", path(100_000))));
    assert!(big(&format!("{head}x = {{ {} = 1 }}\n", path(100_000))));
    // the edge
    assert!(!big(&format!("{head}{} = 1\n", path(SHEET_DEPTH_MAX))));
    assert!(big(&format!("{head}{} = 1\n", path(SHEET_DEPTH_MAX + 1))));
    assert!(!big(&format!("{head}[{}]\n", path(SHEET_DEPTH_MAX))));
    assert!(big(&format!("{head}[{}]\n", path(SHEET_DEPTH_MAX + 1))));
    // dots in a quoted key, in a string value and in a float are no segments
    assert!(!big(&format!(
        "{head}\"{}\" = 1\ny = \"{}\"\nz = 1.5\n",
        path(100),
        path(100)
    )));
}

#[test]
fn a_count_refusal_names_a_row_index_never_a_value_of_the_sheet() {
    let secret = "hunter2-SECRET";
    let fields = "{ name = \"a\" },".repeat(501);
    let text = format!(
        "module = \"m\"\ncontract = \"m\"\ncontract_version = \"0.1.0\"\ncommands = []\n[[kinds]]\nkind = \"{secret}\"\nfield = [{fields}]\n"
    );
    let problem = read_sheet(&text).expect_err("too many fields");
    assert_eq!(problem.code, "sheet-too-large");
    assert!(!problem.to_string().contains(secret), "{problem}");
}
