//! The table set a read fills, and why a read cannot be made.

use std::sync::Arc;

use crate::api::{
    BatchBy, Batches, DelimiterChoice, ReadOptions, SpecChoice, read, read_tree_with, read_with,
};
use crate::delimiters::Delimiters;
use crate::document::DocumentError;
use crate::process::ReadingError;
use crate::spec::test_support::two_parents_with;
use crate::spec::{AutomaticTablesError, BatchesError, Spec, TableSet};

const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");

#[test]
fn a_default_reading_derives_nothing_and_every_table_derives_once() {
    let spec = Arc::new(Spec::builtin_835());
    let given = || ReadOptions {
        spec: SpecChoice::Given(Arc::clone(&spec)),
        ..ReadOptions::default()
    };
    let declared = read(SAMPLE, given()).unwrap();
    assert!(spec.every.get().is_none());
    assert_eq!(declared.tables.len(), spec.tables().len());
    let (every, _) = read_tree_with(SAMPLE, given(), TableSet::All).unwrap();
    assert!(spec.every.get().is_some());
    assert_eq!(
        every.tables.len(),
        spec.tables_of(TableSet::All).unwrap().len()
    );
}

#[test]
fn every_table_of_a_spec_that_cannot_derive_them_is_a_typed_error() {
    let spec = Arc::new(two_parents_with(
        r#","tables":{"claim":{"loops":["line"]}}"#,
    ));
    let refused = AutomaticTablesError::NameOfAutomaticTable {
        name: "claim".into(),
    };
    let bytes = b"ST~AA~BB~CM*A~LN~SE~";
    let options = || ReadOptions {
        spec: SpecChoice::Given(Arc::clone(&spec)),
        delimiters: DelimiterChoice::Given(Delimiters::new(b'*', b':', b'~')),
        mask: None,
    };
    let error = read_with(&bytes[..], options(), TableSet::All).unwrap_err();
    assert_eq!(error, ReadingError::Automatic(refused.clone()));
    let tree = read_tree_with(&bytes[..], options(), TableSet::All).map(|_| ());
    assert_eq!(tree.unwrap_err(), ReadingError::Automatic(refused.clone()));
    let held = &spec;
    let batches = ReadOptions {
        spec: SpecChoice::Given(held),
        delimiters: DelimiterChoice::Given(Delimiters::new(b'*', b':', b'~')),
        mask: None,
    };
    let by = BatchBy::Loop("claim".into());
    let error = Batches::new(bytes, batches, &by, TableSet::All).unwrap_err();
    assert_eq!(error, BatchesError::Automatic(refused));
}

#[test]
fn a_reading_error_writes_its_inner_text_in_full_and_chains_nothing() {
    let options = ReadOptions::<Arc<Spec>>::default();
    let document = read_with(&b"GS*HP~"[..], options, TableSet::All).unwrap_err();
    assert!(matches!(
        document,
        ReadingError::Document(DocumentError::Isa(_))
    ));
    let automatic = ReadingError::Automatic(AutomaticTablesError::ReservedName {
        table: "line".into(),
        column: "claim".into(),
    });
    let texts = [&document, &automatic].map(ToString::to_string);
    assert_eq!(
        texts,
        [
            "input does not start with an ISA segment (found bytes [47 53 2a 48 50 7e])",
            "automatic table \"line\" column \"claim\": the name \"claim\" is taken by the reference column of a table above; rename the occurrence or the loop it comes from",
        ]
    );
    for error in [document, automatic] {
        assert!(std::error::Error::source(&error).is_none(), "{error}");
    }
}
