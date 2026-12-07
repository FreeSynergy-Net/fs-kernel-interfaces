//! The rules themselves: a careful object passes, a careless one is named.

use std::any::Any;

use fs_kernel_catalogs::conformance::{Sample, run_catalog, run_exchange};
use fs_kernel_catalogs::registry::Keyed;
use fs_kernel_catalogs::{
    Catalog, CatalogError, Claims, Delta, Entry, EntryId, Exchange, Imported, Listing, Page, Query,
    Reading, Source, Vouched,
};
use fs_kernel_signing::Digest;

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

/// `careful` says whether it looks at the proof; it knows the one hash of the sample.
struct Format {
    careful: bool,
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
    fn read(&self, _: &[u8], vouched: &Vouched) -> Result<Reading, CatalogError> {
        if self.careful && vouched.seen().digest != digest('a') {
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

fn digest(c: char) -> Digest {
    Digest::parse(&c.to_string().repeat(64)).unwrap()
}

fn sample() -> Sample<'static> {
    Sample {
        bytes: b"file",
        digest: digest('a'),
        other: digest('b'),
    }
}

#[test]
fn an_object_that_checks_the_proof_passes() {
    let format = Format { careful: true };
    let read = run_exchange(&format, &sample());
    assert!(read.failures.is_empty(), "{:?}", read.failures);
    let report = run_catalog(&mut Shelf::default(), &format, &sample());
    assert!(report.failures.is_empty(), "{:?}", report.failures);
}

#[test]
fn an_object_that_ignores_the_proof_is_named() {
    let format = Format { careful: false };
    assert_eq!(run_exchange(&format, &sample()).failures.len(), 1);
    assert_eq!(
        run_catalog(&mut Shelf::default(), &format, &sample())
            .failures
            .len(),
        2
    );
}
