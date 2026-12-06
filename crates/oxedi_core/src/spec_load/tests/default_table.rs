//! The `default_table` section: what the built-in specs declare, and the
//! refusal of a table the spec does not define.

use crate::spec::Spec;
use crate::spec::test_support::{loaded, patched};

/// One table `heads` with a text column `id`.
const SPEC: &str = r#"{"name":"t",
    "loops":{"A":{"trigger":{"segment":"AA"},"occurrences":{"aa":{"segment":"AA","pos":0}}}},
    "segments":{"AA":{"elements":{"1":{"name":"id","type":"AN"}}}},
    "tables":{"heads":{"loops":["A"],"columns":{"id":{"segment":"AA","element":1}}}}}"#;

#[test]
fn the_builtin_835_shows_the_claims_table_by_default() {
    for spec in [Spec::builtin_835(), Spec::builtin_835_4010()] {
        assert_eq!(spec.default_table(), Some("claims"));
    }
}

#[test]
fn a_default_table_the_spec_does_not_define_is_rejected() {
    let base = loaded(SPEC);
    let err = patched(&base, r#"{"default_table":"nope"}"#).unwrap_err();
    assert_eq!(
        err.to_string(),
        "applying patch: default_table names the table \"nope\", which the spec does not \
         define; its tables are: heads, edges"
    );
    let spec = patched(&base, r#"{"default_table":"heads"}"#).unwrap();
    assert_eq!(spec.default_table(), Some("heads"));
}

#[test]
fn a_default_table_that_is_not_a_text_fails_at_its_path() {
    let err = patched(&loaded(SPEC), r#"{"default_table":3}"#).unwrap_err();
    assert_eq!(
        err.to_string(),
        "applying patch: spec: at default_table: invalid type: integer `3`, expected a string"
    );
}
