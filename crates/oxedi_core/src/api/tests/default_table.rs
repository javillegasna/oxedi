use crate::api::default_table;
use crate::spec::test_support::{builtin, loaded, nested, patched};
use crate::spec_load::{Builtin, Version};

/// One transaction loop with a control, and one declared table of its claims.
const ENVELOPED: &str = r#"{"name":"t",
    "loops":{
        "set":{"trigger":{"segment":"ST"},"end":"SE","occurrences":{"st":{"segment":"ST","pos":0}},
            "control":{"opener_element":2,"closer_element":2,"count_element":1,"count":"segments"}},
        "claim":{"parent":"set","trigger":{"segment":"CL"},"occurrences":{"cl":{"segment":"CL","pos":0}}}
    },
    "segments":{"CL":{"elements":{"1":{"name":"id","type":"AN"}}}},
    "tables":{"claims":{"loops":["claim"],"columns":{"id":{"segment":"CL","element":1}}}}}"#;

#[test]
fn a_declared_default_table_stays_the_default() {
    for version in [Version::V5010, Version::V4010] {
        assert_eq!(default_table(&builtin(version).spec), Some("claims"));
    }
    let professional = &Builtin::find("837", Version::V5010).unwrap().spec;
    assert_eq!(default_table(professional), Some("2300"));
    let spec = patched(&loaded(ENVELOPED), r#"{"default_table":"claims"}"#).unwrap();
    assert_eq!(default_table(&spec), Some("claims"));
}

#[test]
fn a_builtin_that_declares_none_gives_its_transaction_table() {
    let mut without = 0;
    for builtin in Builtin::all() {
        let spec = &builtin.spec;
        if spec.default_table().is_some() {
            continue;
        }
        without += 1;
        assert_eq!(default_table(spec), Some("transaction"), "{}", builtin.id);
    }
    assert!(without > 0);
}

#[test]
fn a_custom_spec_gives_the_table_of_its_innermost_envelope_loop() {
    assert_eq!(default_table(&loaded(ENVELOPED).spec), Some("set"));
}

#[test]
fn a_spec_without_an_envelope_loop_has_no_default_table() {
    assert_eq!(default_table(&nested()), None);
}
