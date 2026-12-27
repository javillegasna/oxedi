use std::sync::Arc;

use super::transaction::interchange;
use crate::api::{
    Batch, BatchBy, Batches, ChosenSpec, DelimiterChoice, ReadOptions, SpecChoice,
    check_transaction,
};
use crate::delimiters::{Delimiters, IsaError};
use crate::document::Document;
use crate::process::Processor;
use crate::spec::test_support::{builtin, nested, two_parents_with};
use crate::spec::{AutomaticTablesError, BatchLoopError, BatchesError, OtherTransaction, TableSet};
use crate::spec_load::{Builtin, Version};
use crate::tokenizer::Tokenizer;

/// A 4010 file with two claims, so cutting at the claim loop gives batches.
const TWO_CLAIMS: &[u8] = include_bytes!("../../../tests/fixtures/multi_claim_sample.txt");

fn unknown() -> BatchLoopError {
    BatchLoopError::Unknown {
        by: "x".into(),
        loops: vec!["a".into(), "b".into()],
    }
}

#[test]
fn the_innermost_envelope_is_the_transaction() {
    for builtin in crate::spec_load::Builtin::all() {
        let spec = &builtin.spec;
        assert_eq!(
            BatchBy::default().resolve(spec),
            Ok(spec.loop_id("transaction").unwrap())
        );
    }
}

#[test]
fn a_named_loop_resolves_to_its_id() {
    let spec = builtin(crate::spec_load::Version::V5010).spec;
    let by = BatchBy::Loop("2000".into());
    assert_eq!(by.resolve(&spec), Ok(spec.loop_id("2000").unwrap()));
}

#[test]
fn a_spec_without_envelope_loops_has_no_innermost() {
    assert_eq!(
        BatchBy::InnermostEnvelope.resolve(&nested()),
        Err(BatchLoopError::NoEnvelope)
    );
    let by = BatchBy::Loop("nope".into()).resolve(&nested());
    assert_eq!(
        by.unwrap_err().to_string(),
        r#"by "nope": the spec has no such loop; its loops are A, B, C"#
    );
}

#[test]
fn each_variant_writes_its_text() {
    assert_eq!(
        unknown().to_string(),
        r#"by "x": the spec has no such loop; its loops are a, b"#
    );
    assert_eq!(
        BatchLoopError::NoEnvelope.to_string(),
        "the spec has no envelope loop (a loop whose end segment checks it) to cut batches at; \
         name a loop"
    );
}

/// The batches of `bytes` read with the spec its header declares.
fn declared<'a>(bytes: &'a [u8], by: &BatchBy) -> Result<Batches<'a>, BatchesError> {
    Batches::new(bytes, ReadOptions::default(), by, TableSet::Declared)
}

/// The batches of `bytes` cut at `by`, from a processor fed by hand.
fn batches_by_hand(bytes: &[u8], builtin: &Builtin, by: &BatchBy) -> Vec<Batch> {
    let by = by.resolve(&builtin.spec).unwrap();
    let segments = Tokenizer::new(bytes).unwrap();
    let mut processor = Processor::new(&builtin.spec, segments.delimiters());
    let (mut batches, mut diagnostics) = (Vec::new(), Vec::new());
    for segment in segments {
        let output = processor.feed(&segment);
        diagnostics.extend_from_slice(output.diagnostics());
        if output.events().iter().any(|event| event.closes(by)) {
            let tables = processor.take_tables();
            let diagnostics = std::mem::take(&mut diagnostics);
            batches.push(Batch {
                tables,
                diagnostics,
            });
        }
    }
    diagnostics.extend_from_slice(processor.finish().diagnostics());
    let last = Batch {
        tables: processor.take_tables(),
        diagnostics,
    };
    batches.extend(Some(last).filter(|batch| !batch.is_empty()));
    batches
}

#[test]
fn batches_from_bytes_equal_batches_from_segments() {
    let builtin = Builtin::select(Tokenizer::new(TWO_CLAIMS).unwrap());
    let by = BatchBy::Loop("2100".into());
    let batches = declared(TWO_CLAIMS, &by).unwrap();
    assert!(
        matches!(batches.spec(), ChosenSpec::Builtin(chosen) if std::ptr::eq(*chosen, builtin))
    );
    let found: Vec<Batch> = batches.collect();
    assert_eq!(found.len(), 2, "one batch per claim");
    assert_eq!(found, batches_by_hand(TWO_CLAIMS, builtin, &by));
}

#[test]
fn batches_refuse_bytes_without_a_header() {
    let bytes = b"GS*HP*A*B~ST*835*1~";
    let header = DelimiterChoice::FromHeader.tokenizer(bytes).unwrap_err();
    let error = declared(bytes, &BatchBy::default()).unwrap_err();
    assert_eq!(error.to_string(), header.to_string());
    assert_eq!(error, BatchesError::Delimiters(header));
}

/// One error of each variant.
fn batches_errors() -> [BatchesError; 3] {
    let header = IsaError::NotIsa {
        found: b"GS".to_vec(),
        byte_order_mark: false,
        whitespace: 0,
    };
    [
        BatchesError::Delimiters(header),
        BatchesError::Loop(unknown()),
        BatchesError::Automatic(AutomaticTablesError::NameOfAutomaticTable {
            name: "claim".into(),
        }),
    ]
}

#[test]
fn each_batches_error_writes_its_inner_text_in_full() {
    let texts = batches_errors().map(|error| error.to_string());
    assert_eq!(
        texts,
        [
            "input does not start with an ISA segment (found bytes [47 53])",
            r#"by "x": the spec has no such loop; its loops are a, b"#,
            r#"table "claim": the name "claim" is taken by an automatic table, which each loop that repeats and each segment that repeats inside a loop gets; choose another name"#,
        ]
    );
}

#[test]
fn a_batches_error_chains_no_source_its_text_already_prints() {
    for error in batches_errors() {
        assert!(std::error::Error::source(&error).is_none(), "{error}");
    }
}

#[test]
fn batches_cut_when_any_copy_closes() {
    let spec = Arc::new(two_parents_with(
        r#","tables":{"claims":{"loops":["claim"],"columns":{"id":{"segment":"CM","element":1}}}}"#,
    ));
    let bytes = b"ST~AA~BB~CM*A~LN~CC~CM*B~LN~CM*C~SE~";
    let delimiters = DelimiterChoice::Given(Delimiters::new(b'*', b':', b'~'));
    let by = BatchBy::Loop("claim".into());
    let options = ReadOptions {
        spec: SpecChoice::Given(&spec),
        delimiters,
        ..ReadOptions::default()
    };
    let batches = Batches::new(bytes, options, &by, TableSet::Declared).unwrap();
    let rows = |batch: Batch| batch.tables.get("claims").map_or(0, |claims| claims.len());
    // One batch per claim, under either parent.
    assert_eq!(batches.map(rows).collect::<Vec<_>>(), [1, 1, 1]);
}

#[test]
fn an_unknown_batch_loop_lists_each_name_once() {
    let by = "zz".to_string();
    let error = BatchBy::Loop(by.clone()).resolve(&two_parents_with(""));
    let loops = ["a", "b", "c", "claim", "line", "top"]
        .map(String::from)
        .into();
    assert_eq!(error, Err(BatchLoopError::Unknown { by, loops }));
}

/// What the stream's check and the document's say of `bytes` read with the
/// built-in of `transaction` at `version`: one answer, asserted equal.
fn checked(bytes: &[u8], transaction: &str, version: Version) -> Result<(), OtherTransaction> {
    let spec = &*Builtin::find(transaction, version).unwrap().spec;
    let options = ReadOptions {
        spec: SpecChoice::Given(spec),
        ..ReadOptions::default()
    };
    let batches = Batches::new(bytes, options, &BatchBy::default(), TableSet::Declared).unwrap();
    let streamed = batches.check_transaction();
    let document = Document::parse(bytes).unwrap();
    assert_eq!(streamed, check_transaction(spec, &document));
    streamed
}

#[test]
fn a_stream_of_another_transaction_set_is_refused_as_its_document_is() {
    let claim = interchange("005010X222A1", "837");
    for version in Version::ALL {
        let refused = checked(&claim, "835", version).unwrap_err();
        assert_eq!((refused.segment, refused.found.as_str()), (2, "837"));
    }
    let payment = interchange("005010X221A1", "835");
    let refused = checked(&payment, "837", Version::V5010).unwrap_err();
    assert_eq!(
        (refused.at.as_str(), refused.found.as_str()),
        ("ST01", "835")
    );
}

#[test]
fn a_stream_that_declares_the_specs_version_is_not_refused() {
    let payment = interchange("005010X221A1", "835");
    assert_eq!(checked(&payment, "835", Version::V5010), Ok(()));
    let typo = interchange("005010X221A1", "853");
    assert_eq!(checked(&typo, "835", Version::V5010), Ok(()));
    let undeclared = interchange("005010", "835");
    assert_eq!(checked(&undeclared, "835", Version::V5010), Ok(()));
}

#[test]
fn a_refused_header_after_the_first_is_found_with_its_index() {
    let mut bytes = interchange("005010", "835");
    let tail = bytes.split_off(bytes.windows(3).position(|w| w == b"GE*").unwrap());
    bytes.extend_from_slice(b"ST*837*0002~SE*2*0002~");
    bytes.extend_from_slice(&tail);
    let refused = checked(&bytes, "835", Version::V5010).unwrap_err();
    assert_eq!((refused.segment, refused.found.as_str()), (4, "837"));
}

#[test]
fn the_check_takes_no_segment_from_the_batches() {
    let by = BatchBy::Loop("2100".into());
    let builtin = Builtin::select(Tokenizer::new(TWO_CLAIMS).unwrap());
    let batches = declared(TWO_CLAIMS, &by).unwrap();
    assert_eq!(batches.check_transaction(), Ok(()));
    let found: Vec<Batch> = batches.collect();
    assert_eq!(found, batches_by_hand(TWO_CLAIMS, builtin, &by));
}
