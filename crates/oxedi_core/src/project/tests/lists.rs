//! Lists a row carries from a loop above it, picks, and one too large.

use super::{OffsetLimit, delimiters, rendered, rows, stream};
use crate::delimiters::Delimiters;
use crate::diagnostic::Diagnostic;
use crate::engine::LoopEngine;
use crate::project::Projector;
use crate::spec::Spec;
use crate::tokenizer::Tokenizer;

const REPEATS: &str = r#"{"name":"t","loops":{
    "a":{"trigger":{"segment":"AA"},"occurrences":{"aa":{"segment":"AA","pos":1},"codes":{"segment":"A1","pos":2,"max":2}}},
    "b":{"parent":"a","trigger":{"segment":"BB"},"occurrences":{"bb":{"segment":"BB","pos":3}}}},
    "segments":{"A1":{"elements":{"1":{"name":"code","type":"AN","max_repetitions":9}}}},
    "tables":{"bs":{"loops":["b"],"columns":{
        "first":{"loop":"a","occurrence":"codes","element":1},
        "last":{"loop":"a","occurrence":"codes","pick":"last","element":1}}}}}"#;

fn repeating() -> Delimiters {
    delimiters().with_repetition(b'^')
}

#[test]
fn a_list_read_above_the_anchor_is_carried_to_each_row() {
    let spec = Spec::from_json(REPEATS).unwrap();
    let mut projector = Projector::new(&spec, &repeating());
    let input = "AA~A1*x^y~A1*z~BB~BB~AA~BB~";
    let tables = stream(&mut LoopEngine::new(&spec), &mut projector, input);
    assert_eq!(
        rows(&tables, "bs"),
        [
            "row | segment | first | last",
            "1 | 3 | [x, y] | [z]",
            "2 | 4 | [x, y] | [z]",
            "3 | 6 | ∅ | ∅",
        ]
    );
}

#[test]
fn a_list_no_column_can_hold_is_null_and_reported() {
    let spec = Spec::from_json(REPEATS).unwrap();
    let mut engine = LoopEngine::new(&spec);
    let mut projector = Projector::new(&spec, &repeating());
    let _limit = OffsetLimit::set(3);
    let mut found: Vec<Diagnostic> = Vec::new();
    for segment in Tokenizer::with_delimiters(b"AA~A1*ab^cd~BB~", repeating()) {
        let events = engine.feed(&segment).to_vec();
        found.extend_from_slice(projector.on(&segment, &events, engine.path()));
    }
    projector.finish(engine.finish());
    assert_eq!(rows(&projector.take_tables(), "bs")[1], "1 | 2 | ∅ | ∅");
    let dropped = |column: &str| {
        format!(
            "SNIP 2 · text for column \"{column}\" of table \"bs\" was not stored: it would bring the column to 4 bytes and a column holds at most 2147483647 · segment #1 · at a#1 · datum \"\""
        )
    };
    assert_eq!(rendered(&found), [dropped("first"), dropped("last")]);
}

#[test]
fn a_part_of_a_repeating_element_is_refused() {
    let refused = |table: &str, column: &str| {
        format!(
            "table \"{table}\" column \"{column}\": element 1 of segment \"A1\" repeats up to 9 times, so a column holds the list of its repetitions; read it whole, with \"element\": 1 and no \"component\" or \"group_element\""
        )
    };
    let whole = r#""first":{"loop":"a","occurrence":"codes","element":1}"#;
    let part = whole.replace("\"element\":1", "\"element\":1,\"component\":1");
    let error = Spec::from_json(&REPEATS.replace(whole, &part)).unwrap_err();
    assert_eq!(error.to_string(), refused("bs", "first"));
    let bs = REPEATS.split_once("\"tables\"").unwrap().0;
    let grouped = r#""tables":{"g":{"loops":["a"],"segment":"A1","repeat":{"from":1,"step":1},"columns":{"c":{"group_element":0}}}}}"#;
    let error = Spec::from_json(&format!("{bs}{grouped}")).unwrap_err();
    assert_eq!(error.to_string(), refused("g", "c"));
}
