//! The write plan refuses a table or column that writes a loop under several
//! parents, once per table or column, naming the loop with the parent list.

use crate::spec::test_support::two_parents_with;
use crate::write::WritePlan;

/// The text of every refusal of [`two_parents_with`] the `tables` JSON.
fn refusals(tables: &str) -> Vec<String> {
    let spec = two_parents_with(&format!(r#","tables":{tables}"#));
    match WritePlan::new(&spec) {
        Ok(_) => Vec::new(),
        Err(error) => error.refusals.iter().map(ToString::to_string).collect(),
    }
}

#[test]
fn a_table_anchored_on_a_loop_under_two_parents_is_refused_with_its_parents() {
    assert_eq!(
        refusals(r#"{"claims":{"loops":["claim"],"columns":{"id":{"segment":"CM","element":1}}}}"#),
        [
            "table \"claims\" is anchored on loop \"claim\", which sits under several parents (\"b\", \"c\"); a declared table does not write a loop under several parents yet, the automatic tables of the spec do"
        ]
    );
}

#[test]
fn a_table_anchored_inside_a_loop_under_two_parents_names_that_loop() {
    assert_eq!(
        refusals(r#"{"lines":{"loops":["line"],"columns":{"id":{"segment":"LN","element":1}}}}"#),
        [
            "table \"lines\" is anchored on loop \"line\" inside loop \"claim\", which sits under several parents (\"b\", \"c\"); a declared table does not write a loop under several parents yet, the automatic tables of the spec do"
        ]
    );
}

#[test]
fn a_segment_table_in_a_loop_under_two_parents_is_refused() {
    assert_eq!(
        refusals(r#"{"lines":{"loops":["line"],"segment":"LN","columns":{"id":{"element":1}}}}"#),
        [
            "table \"lines\" is anchored on loop \"line\" inside loop \"claim\", which sits under several parents (\"b\", \"c\"); a declared table does not write a loop under several parents yet, the automatic tables of the spec do"
        ]
    );
}

/// A table anchored on `anchor` with a column that reads the claim.
fn reading_the_claim_from(anchor: &str) -> String {
    format!(
        r#"{{"heads":{{"loops":["{anchor}"],"columns":{{
            "claim_id":{{"loop":"claim","segment":"CM","element":1}}}}}}}}"#
    )
}

#[test]
fn a_column_that_reads_two_copies_of_a_loop_is_refused() {
    // From `a` and from `b` the column reads the claim under `b` and the one
    // under `c`, which sits inside `b`.
    for anchor in ["a", "b"] {
        assert_eq!(
            refusals(&reading_the_claim_from(anchor)),
            [
                "table \"heads\" column \"claim_id\" reads loop \"claim\", which sits under several parents (\"b\", \"c\"); a declared table does not write a loop under several parents yet, the automatic tables of the spec do"
            ],
            "{anchor}"
        );
    }
}

#[test]
fn a_column_that_reads_one_copy_of_a_loop_writes_that_copy() {
    // From `c` the column reads only the claim under `c`: its own lineage.
    assert_eq!(refusals(&reading_the_claim_from("c")), Vec::<String>::new());
}
