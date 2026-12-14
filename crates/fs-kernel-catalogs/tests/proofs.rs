//! The rules of `FileName` and the empty answer of `NoProofs`.

use fs_kernel_catalogs::conformance::run_proofs;
use fs_kernel_catalogs::{FileName, NameRefusal, NoProofs, ProofFault, Proofs};

#[test]
fn the_names_of_a_signature_and_of_a_tuf_chain_are_names() {
    for name in [
        "catalog.xml",
        "catalog.xml.asc",
        "timestamp.json",
        "3.root.json",
        "role-a_1.json",
    ] {
        assert_eq!(
            FileName::parse(name).map(|n| n.as_str().to_owned()),
            Ok(name.to_owned())
        );
    }
}

#[test]
fn a_path_a_parent_and_a_hidden_file_are_refused() {
    assert_eq!(FileName::parse(""), Err(NameRefusal::Empty));
    assert_eq!(FileName::parse(".."), Err(NameRefusal::Start));
    assert_eq!(FileName::parse(".git"), Err(NameRefusal::Start));
    assert_eq!(FileName::parse("-rf"), Err(NameRefusal::Start));
    for name in [
        "a/b", "a\\b", "a/../b", "a b", "a\0b", "a%2fb", "aä.json", "a:b",
    ] {
        assert_eq!(
            FileName::parse(name),
            Err(NameRefusal::Character),
            "{name:?}"
        );
    }
}

#[test]
fn a_name_is_one_plain_file_on_windows_too() {
    for name in ["a.", "root.json.", "a.."] {
        assert_eq!(FileName::parse(name), Err(NameRefusal::End), "{name:?}");
    }
    for name in [
        "con",
        "nul.json",
        "aux.tar.gz",
        "prn.x",
        "com1",
        "com9.json",
        "lpt1",
        "lpt9.asc",
    ] {
        assert_eq!(FileName::parse(name), Err(NameRefusal::Device), "{name:?}");
    }
    for name in ["CON", "Nul.json", "Catalog.xml", "catalog.XML"] {
        assert!(FileName::parse(name).is_err(), "{name:?}");
    }
    for name in [
        "console.json",
        "com0",
        "com10.json",
        "lpt",
        "null",
        "1.con.json",
    ] {
        assert!(FileName::parse(name).is_ok(), "{name:?}");
    }
}

#[test]
fn a_name_is_at_most_255_bytes() {
    assert!(FileName::parse(&"a".repeat(255)).is_ok());
    assert_eq!(FileName::parse(&"a".repeat(256)), Err(NameRefusal::TooLong));
}

#[test]
fn a_source_that_delivered_nothing_has_no_file_of_any_name() {
    let name = FileName::parse("catalog.xml.asc").expect("a name");
    assert_eq!(NoProofs.proof(&name, 1024), Ok(None));
}

/// One file beside the catalog. `cuts` is the mistake the rules must catch: it hands over the head of a file that is too large.
#[derive(Debug)]
struct One {
    name: FileName,
    bytes: Vec<u8>,
    cuts: bool,
}

impl Proofs for One {
    fn proof(&self, name: &FileName, limit: usize) -> Result<Option<Vec<u8>>, ProofFault> {
        if *name != self.name {
            return Ok(None);
        }
        match (self.bytes.len() <= limit, self.cuts) {
            (true, _) => Ok(Some(self.bytes.clone())),
            (false, true) => Ok(Some(self.bytes[..limit].to_vec())),
            (false, false) => Err(ProofFault::TooLarge),
        }
    }
}

fn one(cuts: bool) -> One {
    One {
        name: FileName::parse("timestamp.json").expect("a name"),
        bytes: b"{}".to_vec(),
        cuts,
    }
}

#[test]
fn a_delivery_that_keeps_the_limit_passes_the_rules() {
    let (source, absent) = (one(false), FileName::parse("2.root.json").expect("a name"));
    let report = run_proofs(&source, (&source.name, &source.bytes), &absent);
    assert_eq!(
        (report.failures().len(), report.checked()),
        (0, 4),
        "{:?}",
        report.failures()
    );
}

#[test]
fn a_delivery_that_cuts_a_large_file_fails_the_rules() {
    let (source, absent) = (one(true), FileName::parse("2.root.json").expect("a name"));
    let report = run_proofs(&source, (&source.name, &source.bytes), &absent);
    assert_eq!(report.failures().len(), 1, "{:?}", report.failures());
}
