//! The `gantt` contract: the file reads, the typed names accept only declared words, no `lane`, the relation words are RFC 9253.
//!
//! Pattern: none (test).

use fs_kernel_interfaces::decision::Decide;
use fs_kernel_interfaces::object::renderer_contract::{
    ContractProblem, GANTT_SOURCE, GanttKind, GanttPath, GanttRelation, RendererContract,
    ValueWord, gantt,
};

#[test]
fn the_file_inside_the_crate_is_the_included_text() {
    let on_disk = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/renderers/gantt.toml"),
    )
    .expect("the contract lies in crates/fs-kernel-interfaces/data/renderers");
    assert_eq!(on_disk, GANTT_SOURCE);
}

#[test]
fn the_contract_names_its_renderer_and_its_kinds() {
    assert_eq!(gantt().renderer().to_string(), "gantt");
    assert_eq!(gantt().version().to_string(), "0.1.0");
    let kinds: Vec<String> = GanttKind::all().iter().map(ToString::to_string).collect();
    for want in [
        "gantt.chart",
        "gantt.row",
        "gantt.bar",
        "gantt.milestone",
        "gantt.unplaced",
        "gantt.doubt",
        "gantt.edge",
    ] {
        assert!(kinds.iter().any(|k| k == want), "{want} is declared");
    }
}

#[test]
fn an_undeclared_kind_or_path_is_refused_at_the_edge() {
    assert!(GanttKind::parse("gantt.row").is_ok());
    assert!(matches!(
        GanttKind::parse("gantt.lane"),
        Err(ContractProblem::Undeclared(_))
    ));
    assert!(GanttKind::parse("").is_err());
    let bar = GanttKind::parse("gantt.bar").unwrap();
    assert_eq!(
        GanttPath::of(&bar, "slack").unwrap().to_string(),
        "gantt.bar.slack"
    );
    assert!(GanttPath::of(&bar, "lane").is_err());
    assert!(
        GanttPath::of(&bar, "title").is_err(),
        "title belongs to the row"
    );
}

#[test]
fn no_kind_or_path_is_called_lane_until_g7() {
    for kind in GanttKind::all() {
        assert!(!kind.as_str().contains("lane"));
        assert!(
            GanttPath::all_of(&kind)
                .iter()
                .all(|p| p.as_str() != "lane")
        );
    }
}

#[test]
fn the_edge_words_are_the_rfc_9253_reltype_words() {
    let words: Vec<String> = GanttRelation::all()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        words,
        [
            "FINISHTOSTART",
            "FINISHTOFINISH",
            "STARTTOSTART",
            "STARTTOFINISH"
        ]
    );
    assert!(GanttRelation::parse("STARTTOFINISH").is_ok());
    assert!(GanttRelation::parse("FS").is_err(), "no own abbreviations");
    assert!(GanttRelation::parse("finishtostart").is_err());
}

#[test]
fn a_doubt_value_takes_only_its_words() {
    let doubt = GanttKind::parse("gantt.doubt").unwrap();
    let what = GanttPath::of(&doubt, "what").unwrap();
    assert!(
        what.rule()
            .decide(&ValueWord::new("no-duration"))
            .granted()
            .is_some()
    );
    assert!(
        what.rule()
            .decide(&ValueWord::new("lazy"))
            .granted()
            .is_none()
    );
}

#[test]
fn a_broken_file_is_refused_with_the_reason() {
    assert!(matches!(
        RendererContract::parse("="),
        Err(ContractProblem::NotToml(_))
    ));
    assert!(matches!(
        RendererContract::parse("version = \"1\""),
        Err(ContractProblem::Missing(_))
    ));
    let twice = "renderer = \"x\"\nversion = \"1.0.0\"\n[[kind]]\nname = \"a.b\"\nrole = \"r\"\n[[kind]]\nname = \"a.b\"\nrole = \"r\"\n";
    assert!(matches!(
        RendererContract::parse(twice),
        Err(ContractProblem::Twice(_))
    ));
    let bad_type = "renderer = \"x\"\nversion = \"1.0.0\"\n[[kind]]\nname = \"a.b\"\nrole = \"r\"\n[[kind.value]]\npath = \"p\"\ntype = \"float\"\n";
    assert!(matches!(
        RendererContract::parse(bad_type),
        Err(ContractProblem::Malformed(_))
    ));
}

#[test]
fn a_listed_word_that_is_not_text_is_refused() {
    let bad = "renderer = \"x\"\nversion = \"1.0.0\"\n[[kind]]\nname = \"a.b\"\nrole = \"r\"\n[[kind.value]]\npath = \"p\"\ntype = \"word\"\nwords = [\"ok\", 3]\n";
    assert!(matches!(
        RendererContract::parse(bad),
        Err(ContractProblem::Malformed(_))
    ));
    let no_version = "renderer = \"x\"\nversion = \"one\"\n";
    assert!(matches!(
        RendererContract::parse(no_version),
        Err(ContractProblem::Malformed(_))
    ));
}
