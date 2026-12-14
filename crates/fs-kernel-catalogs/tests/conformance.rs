//! The rules themselves: a careful object passes, a careless one is named.

use std::any::Any;
use std::fmt::Write;

use fs_kernel_catalogs::conformance::{Sample, run_catalog, run_exchange};
use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::{
    Catalog, CatalogError, Claims, Delta, Entry, EntryId, Exchange, Imported, Listing, Page, Query,
    Reading, Source, Vouched,
};
use fs_kernel_signing::Digest;
use sha2::{Digest as _, Sha256};

struct One;
impl Entry for One {
    fn id(&self) -> EntryId {
        EntryId("one".into())
    }
    fn title(&self) -> String {
        String::new()
    }
    fn summary(&self) -> String {
        String::new()
    }
    fn revision(&self) -> String {
        String::new()
    }
    fn property(&self, _: &str) -> Option<String> {
        None
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

const FILE: &[u8] = b"file";

/// How an object under test decides whether the proof fits the bytes.
type Look = fn(&[u8], &Digest) -> bool;

fn measures(bytes: &[u8], proven: &Digest) -> bool {
    digest(bytes) == *proven
}

/// Compares the number in the proof with one it knows and never looks at the bytes.
fn knows_the_number(_: &[u8], proven: &Digest) -> bool {
    digest(FILE) == *proven
}

fn ignores(_: &[u8], _: &Digest) -> bool {
    true
}

struct Format {
    look: Look,
}
impl Keyed for Format {
    fn key(&self) -> &'static str {
        "fake"
    }
}
impl Exchange for Format {
    fn kind(&self) -> &'static str {
        "fake"
    }
    fn writes(&self) -> bool {
        false
    }
    fn claims(&self, _: &[u8]) -> Result<Claims, CatalogError> {
        Ok(Claims {
            serial: 1,
            expires: None,
        })
    }
    fn read(&self, bytes: &[u8], vouched: &Vouched) -> Result<Reading, CatalogError> {
        if !(self.look)(bytes, &vouched.seen().digest) {
            return Err(CatalogError::NotVouched);
        }
        let mut reading = Reading::new();
        reading.entries.push(Box::new(One));
        Ok(reading)
    }
    fn write(&self, _: &[&dyn Entry]) -> Result<Vec<u8>, CatalogError> {
        Err(CatalogError::NotWritable("fake".into()))
    }
}

#[derive(Default)]
struct Shelf(usize);
impl Catalog for Shelf {
    fn kind(&self) -> &'static str {
        "fake"
    }
    fn list(&self, _: &Page) -> Result<Listing, CatalogError> {
        Ok(Listing {
            entries: (0..self.0)
                .map(|_| Box::new(One) as Box<dyn Entry>)
                .collect(),
            next: None,
        })
    }
    fn search(&self, query: &Query) -> Result<Listing, CatalogError> {
        self.list(&query.page)
    }
    fn compare(&self, _: &dyn Catalog) -> Result<Delta, CatalogError> {
        Ok(Delta::default())
    }
    fn import(
        &mut self,
        format: &dyn Exchange,
        bytes: &[u8],
        vouched: &Vouched,
    ) -> Result<Imported, CatalogError> {
        self.0 += format.read(bytes, vouched)?.entries.len();
        Ok(Imported::default())
    }
    fn export(&self, format: &dyn Exchange) -> Result<Vec<u8>, CatalogError> {
        format.write(&[])
    }
    fn add_source(&mut self, _: Source) -> Result<(), CatalogError> {
        Ok(())
    }
    fn sources(&self) -> Vec<Source> {
        Vec::new()
    }
}

fn digest(bytes: &[u8]) -> Digest {
    let mut hex = String::new();
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    Digest::parse(&hex).unwrap()
}

fn sample() -> Sample<'static> {
    Sample {
        bytes: FILE,
        digest: digest(FILE),
        tampered: b"filf",
        other: digest(b"another file"),
    }
}

fn failures(look: Look) -> (Vec<String>, Vec<String>) {
    let format = Format { look };
    (
        run_exchange(&format, &sample())
            .failures()
            .iter()
            .map(ToString::to_string)
            .collect(),
        run_catalog(&mut Shelf::default(), &format, &sample())
            .failures()
            .iter()
            .map(ToString::to_string)
            .collect(),
    )
}

#[test]
fn an_object_that_measures_the_bytes_passes() {
    let (read, import) = failures(measures);
    assert!(read.is_empty(), "{read:?}");
    assert!(import.is_empty(), "{import:?}");
}

#[test]
fn an_object_that_never_looks_at_the_bytes_is_named() {
    let (read, import) = failures(knows_the_number);
    assert_eq!(read, ["read: changed bytes are refused with NotVouched"]);
    assert_eq!(
        import,
        [
            "import: changed bytes are refused with NotVouched",
            "import: changed bytes leave nothing in the catalog",
        ]
    );
}

#[test]
fn an_object_that_ignores_the_proof_is_named() {
    let (read, import) = failures(ignores);
    assert_eq!(read.len(), 2);
    assert_eq!(import.len(), 4);
}
