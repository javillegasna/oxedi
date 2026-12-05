//! Triggers: matching, specificity and ambiguity between siblings.

use crate::spec::test_support::segs;
use crate::spec::*;
use crate::spec_load::*;

#[test]
fn matching_any_finds_a_loop_regardless_of_parent() {
    let spec = Spec::builtin_835();
    let segments = segs(b"SVC*HC:1*10*10~ZZZ*1~");
    assert_eq!(spec.matching_any(&segments[0]), spec.loop_id("2110"));
    assert_eq!(spec.matching_any(&segments[1]), None);
}

#[test]
fn more_specific_trigger_wins_over_a_bare_one() {
    let spec = Spec::from_json(
        r#"{"name":"t","loops":{
                "any":{"trigger":{"segment":"N1"}},
                "payer":{"trigger":{"segment":"N1","where":{"1":"PR"}}}
            }}"#,
    )
    .unwrap();
    let segments = segs(b"N1*PR~N1*PE~");
    assert_eq!(
        spec.matching_child(None, &segments[0]),
        spec.loop_id("payer")
    );
    assert_eq!(spec.matching_child(None, &segments[1]), spec.loop_id("any"));
}

#[test]
fn accepts_covers_segments_and_end() {
    let spec = Spec::builtin_835();
    let transaction = spec.get(spec.loop_id("transaction").unwrap());
    assert!(transaction.accepts(b"BPR"));
    assert!(transaction.accepts(b"SE"));
    assert!(!transaction.accepts(b"CLP"));
}

#[test]
fn an_unknown_key_is_rejected_with_its_key_path() {
    let loop_json = |loop_def: &str| format!(r#"{{"name":"t","loops":{{"env":{loop_def}}}}}"#);
    let cases = [
        (
            r#"{"name":"t","loops":{"a":{"trigger":{"segment":"AA"}}},"tabels":{}}"#.to_string(),
            "spec: at tabels: unknown field `tabels`, expected one of `name`, `version`, `loops`, `tables`, `balancing`, `segments`, `summaries`, `default_table`",
        ),
        (
            loop_json(r#"{"trigger":{"segment":"AA"},"typo":1}"#),
            "spec: at loops.env.typo: unknown field `typo`, expected one of `parent`, `end`, `max`, `usage`, `under`, `occurrences`, `trigger`, `control`",
        ),
        (
            loop_json(r#"{"trigger":{"segment":"AA","wher":{}}}"#),
            "spec: at loops.env.trigger.wher: unknown field `wher`, expected `segment` or `where`",
        ),
        (
            loop_json(
                r#"{"trigger":{"segment":"HD"},"end":"TR","control":{"opener_element":2,"closer_element":2,"count_element":1,"count":"segments","extra":0}}"#,
            ),
            "spec: at loops.env.control.extra: unknown field `extra`, expected one of `opener_element`, `closer_element`, `count_element`, `count`, `fields`",
        ),
    ];
    for (json, expected) in cases {
        let err = Spec::from_json(&json).unwrap_err();
        assert!(matches!(&err, SpecError::Format { .. }), "{json}: {err:?}");
        assert_eq!(err.to_string(), expected, "{json}");
    }
}

#[test]
fn ambiguous_sibling_triggers_are_rejected() {
    let err = Spec::from_json(
        r#"{"name":"t","loops":{
                "a":{"trigger":{"segment":"AA","where":{"1":"X"}}},
                "b":{"trigger":{"segment":"AA","where":{"1":"X"}}}
            }}"#,
    )
    .unwrap_err();
    assert!(
        matches!(&err, SpecError::AmbiguousTrigger { first, second, parent: None, trigger } if first == "a" && second == "b" && trigger.segment == b"AA"),
        "{err}"
    );
    let ok = Spec::from_json(
        r#"{"name":"t","loops":{
                "a":{"trigger":{"segment":"AA","where":{"1":"X"}}},
                "b":{"trigger":{"segment":"AA","where":{"1":"Y"}}}
            }}"#,
    );
    assert!(ok.is_ok(), "different conditions are not ambiguous");
}

#[test]
fn siblings_testing_different_positions_overlap_and_are_rejected() {
    let err = Spec::from_json(
        r#"{"name":"t","loops":{
                "transaction":{"trigger":{"segment":"ST"}},
                "payer":{"parent":"transaction","trigger":{"segment":"N1","where":{"1":"PR"}}},
                "other":{"parent":"transaction","trigger":{"segment":"N1","where":{"2":"X"}}}
            }}"#,
    )
    .unwrap_err();
    assert!(
        matches!(&err, SpecError::OverlappingTriggers { parent: Some(parent), a, b, .. } if parent == "transaction" && a == "other" && b == "payer"),
        "{err:?}"
    );
    assert_eq!(
        err.to_string(),
        "loops \"other\" and \"payer\" under \"transaction\" can open on the same segment: \"other\" on \"N1\" where {2: \"X\"}, \"payer\" on \"N1\" where {1: \"PR\"}, no position they both test requires different values, and neither trigger is more specific than the other"
    );
}

#[test]
fn a_bare_trigger_beside_a_conditioned_sibling_is_a_catch_all_and_loads() {
    let spec = Spec::from_json(
        r#"{"name":"t","loops":{
                "transaction":{"trigger":{"segment":"ST"}},
                "any":{"parent":"transaction","trigger":{"segment":"N1"}},
                "payer":{"parent":"transaction","trigger":{"segment":"N1","where":{"1":"PR"}}}
            }}"#,
    );
    assert!(spec.is_ok(), "{spec:?}");
}

#[test]
fn a_strict_superset_of_conditions_does_not_overlap() {
    let spec = Spec::from_json(
        r#"{"name":"t","loops":{
                "payer":{"trigger":{"segment":"N1","where":{"1":"PR"}}},
                "acme":{"trigger":{"segment":"N1","where":{"1":"PR","2":"X"}}}
            }}"#,
    )
    .unwrap();
    let segments = segs(b"N1*PR*X~N1*PR*Y~");
    assert_eq!(
        spec.matching_child(None, &segments[0]),
        spec.loop_id("acme"),
        "the more specific trigger wins"
    );
    assert_eq!(
        spec.matching_child(None, &segments[1]),
        spec.loop_id("payer")
    );
}

#[test]
fn siblings_that_differ_at_a_shared_position_do_not_overlap() {
    let ok = Spec::from_json(
        r#"{"name":"t","loops":{
                "payer":{"trigger":{"segment":"N1","where":{"1":"PR","2":"X"}}},
                "payee":{"trigger":{"segment":"N1","where":{"1":"PE"}}},
                "other":{"trigger":{"segment":"N3"}}
            }}"#,
    );
    assert!(ok.is_ok(), "{ok:?}");
    let builtin = Spec::builtin_835();
    assert!(builtin.loop_id("1000A").is_some() && builtin.loop_id("1000B").is_some());
}

#[test]
fn overlapping_triggers_display_both_loops_and_their_triggers() {
    let err = SpecError::OverlappingTriggers {
        parent: Some("transaction".into()),
        a: "1000A".into(),
        b: "1000C".into(),
        trigger_a: Box::new(Trigger {
            segment: b"N1".to_vec(),
            conditions: vec![(1, b"PR".to_vec())],
            choices: Vec::new(),
        }),
        trigger_b: Box::new(Trigger {
            segment: b"N1".to_vec(),
            conditions: vec![(2, b"X".to_vec())],
            choices: Vec::new(),
        }),
    };
    assert_eq!(
        err.to_string(),
        "loops \"1000A\" and \"1000C\" under \"transaction\" can open on the same segment: \"1000A\" on \"N1\" where {1: \"PR\"}, \"1000C\" on \"N1\" where {2: \"X\"}, no position they both test requires different values, and neither trigger is more specific than the other"
    );
    assert!(std::error::Error::source(&err).is_none());
    let err = SpecError::OverlappingTriggers {
        parent: None,
        a: "a".into(),
        b: "b".into(),
        trigger_a: Box::new(Trigger {
            segment: b"AA".to_vec(),
            conditions: vec![(1, b"X".to_vec())],
            choices: Vec::new(),
        }),
        trigger_b: Box::new(Trigger {
            segment: b"AA".to_vec(),
            conditions: vec![(2, b"Y".to_vec())],
            choices: Vec::new(),
        }),
    };
    assert_eq!(
        err.to_string(),
        "loops \"a\" and \"b\" under the root can open on the same segment: \"a\" on \"AA\" where {1: \"X\"}, \"b\" on \"AA\" where {2: \"Y\"}, no position they both test requires different values, and neither trigger is more specific than the other"
    );
}

#[test]
fn triggers_render_with_their_conditions_in_position_order() {
    let bare = Trigger {
        segment: b"N1".to_vec(),
        conditions: Vec::new(),
        choices: Vec::new(),
    };
    assert_eq!(
        Selector::trigger(&bare).to_string(),
        "\"N1\" with no conditions"
    );
    let conditioned = Trigger {
        segment: b"N1".to_vec(),
        conditions: vec![(1, b"PR".to_vec()), (3, b"X".to_vec())],
        choices: Vec::new(),
    };
    assert_eq!(
        Selector::trigger(&conditioned).to_string(),
        "\"N1\" where {1: \"PR\", 3: \"X\"}"
    );
}

/// A spec whose loop `p` (trigger `ST`) holds the loops of `children`, each
/// written as `"name": {...}`.
fn under_p(children: &str) -> String {
    format!(r#"{{"name":"t","loops":{{"p":{{"trigger":{{"segment":"ST"}}}},{children}}}}}"#)
}

#[test]
fn a_where_value_may_be_a_list_and_is_written_back_as_read() {
    let json = under_p(
        r#""a":{"parent":"p","trigger":{"segment":"NM1","where":{"1":["DN","P3"]}}},
           "b":{"parent":"p","trigger":{"segment":"NM1","where":{"1":"82"}}}"#,
    );
    let written: serde_json::Value =
        serde_json::from_str(&LoadedSpec::from_json(&json).unwrap().to_json().unwrap()).unwrap();
    let at = |name: &str| written["loops"][name]["trigger"]["where"]["1"].clone();
    assert_eq!(at("a"), serde_json::json!(["DN", "P3"]));
    assert_eq!(at("b"), serde_json::json!("82"));
}

#[test]
fn a_where_value_of_another_shape_is_refused_at_its_path() {
    let json = under_p(r#""a":{"parent":"p","trigger":{"segment":"NM1","where":{"1":5}}}"#);
    let err = Spec::from_json(&json).unwrap_err();
    let SpecError::Format { path, source } = &err else {
        panic!("{err:?}");
    };
    assert!(path.ends_with("trigger.where.1"), "{path}");
    assert!(
        source.to_string().contains("a text or a list of texts"),
        "{source}"
    );
}

#[test]
fn either_listed_code_opens_the_loop_and_another_does_not() {
    let spec = Spec::from_json(&under_p(
        r#""a":{"parent":"p","trigger":{"segment":"NM1","where":{"1":["DN","P3"]}}},
           "b":{"parent":"p","trigger":{"segment":"NM1","where":{"1":"82"}}}"#,
    ))
    .unwrap();
    let p = spec.loop_id("p");
    let segments = segs(b"NM1*DN~NM1*P3~NM1*82~NM1*XX~");
    let child = |at: usize| spec.matching_child(p, &segments[at]);
    assert_eq!(child(0), spec.loop_id("a"));
    assert_eq!(child(1), spec.loop_id("a"));
    assert_eq!(child(2), spec.loop_id("b"));
    assert_eq!(child(3), None);
}

#[test]
fn a_listed_position_the_segment_lacks_or_holds_as_a_composite_does_not_open_the_loop() {
    let spec = Spec::from_json(&under_p(
        r#""a":{"parent":"p","trigger":{"segment":"NM1","where":{"1":["DN","P3"]}}}"#,
    ))
    .unwrap();
    let p = spec.loop_id("p");
    let segments = segs(b"NM1~NM1*DN:X~");
    assert_eq!(spec.matching_child(p, &segments[0]), None);
    assert_eq!(spec.matching_child(p, &segments[1]), None);
}

#[test]
fn a_list_item_that_is_not_a_text_is_refused_at_its_path() {
    let json = under_p(r#""a":{"parent":"p","trigger":{"segment":"NM1","where":{"1":["DN",5]}}}"#);
    let err = Spec::from_json(&json).unwrap_err();
    let SpecError::Format { path, source } = &err else {
        panic!("{err:?}");
    };
    assert!(path.ends_with("trigger.where.1[1]"), "{path}");
    assert!(source.to_string().contains("expected a string"), "{source}");
}

#[test]
fn a_list_of_one_code_compiles_as_the_text() {
    let trigger = |value: &str| {
        let json = under_p(&format!(
            r#""a":{{"parent":"p","trigger":{{"segment":"NM1","where":{{"1":{value}}}}}}}"#
        ));
        let spec = Spec::from_json(&json).unwrap();
        spec.get(spec.loop_id("a").unwrap()).trigger.clone()
    };
    let listed = trigger(r#"["DN"]"#);
    assert_eq!(listed, trigger(r#""DN""#));
    assert!(listed.choices.is_empty(), "{listed:?}");
    assert_eq!(listed.conditions, vec![(1, b"DN".to_vec())]);
}

#[test]
fn a_listed_trigger_reads_as_its_json() {
    let listed = Trigger {
        segment: b"NM1".to_vec(),
        conditions: Vec::new(),
        choices: vec![(1, vec!["DN".to_string(), "P3".to_string()])],
    };
    assert_eq!(
        Selector::trigger(&listed).to_string(),
        "\"NM1\" where {1: [\"DN\", \"P3\"]}"
    );
    let mixed = Trigger {
        segment: b"NM1".to_vec(),
        conditions: vec![(1, b"PR".to_vec()), (3, b"X".to_vec())],
        choices: vec![(2, vec!["DN".to_string(), "P3".to_string()])],
    };
    assert_eq!(
        Selector::trigger(&mixed).to_string(),
        "\"NM1\" where {1: \"PR\", 2: [\"DN\", \"P3\"], 3: \"X\"}"
    );
    let single = Trigger {
        segment: b"N1".to_vec(),
        conditions: vec![(1, b"PR".to_vec())],
        choices: Vec::new(),
    };
    assert_eq!(
        Selector::trigger(&single).to_string(),
        "\"N1\" where {1: \"PR\"}"
    );
}

/// The error of a spec whose loop `p` holds `a` and `b`, both opening on
/// `NM1` with the given `where` values at element 1.
fn siblings_error(a: &str, b: &str) -> SpecError {
    Spec::from_json(&under_p(&format!(
        r#""a":{{"parent":"p","trigger":{{"segment":"NM1","where":{{"1":{a}}}}}}},
           "b":{{"parent":"p","trigger":{{"segment":"NM1","where":{{"1":{b}}}}}}}"#
    )))
    .unwrap_err()
}

#[test]
fn overlapping_code_lists_are_refused() {
    let err = siblings_error(r#"["DN","P3"]"#, r#"["P3","82"]"#);
    assert!(
        matches!(&err, SpecError::OverlappingCodes { parent: Some(parent), a, b, segment, element: 1, code } if parent == "p" && a == "a" && b == "b" && &**segment == "NM1" && &**code == "P3"),
        "{err:?}"
    );
    assert_eq!(
        err.to_string(),
        "loops \"a\" and \"b\" under \"p\" both open on \"NM1\" where element 1 is \"P3\": a code opens one sibling only, so give each code to one of them"
    );
    assert!(std::error::Error::source(&err).is_none());
}

#[test]
fn a_code_inside_a_siblings_list_is_refused() {
    let err = siblings_error(r#"["DN","P3"]"#, r#""P3""#);
    assert!(
        matches!(&err, SpecError::OverlappingCodes { code, .. } if &**code == "P3"),
        "{err:?}"
    );
}

#[test]
fn equal_code_lists_are_the_same_trigger() {
    let err = siblings_error(r#"["DN","P3"]"#, r#"["DN","P3"]"#);
    assert!(
        matches!(&err, SpecError::AmbiguousTrigger { .. }),
        "{err:?}"
    );
    assert_eq!(
        err.to_string(),
        "loops \"a\" and \"b\" under \"p\" share the identical trigger \"NM1\" where {1: [\"DN\", \"P3\"]}"
    );
}

#[test]
fn disjoint_lists_and_a_catch_all_load() {
    let spec = Spec::from_json(&under_p(
        r#""a":{"parent":"p","trigger":{"segment":"NM1","where":{"1":["DN","P3"]}}},
           "b":{"parent":"p","trigger":{"segment":"NM1","where":{"1":"82"}}},
           "c":{"parent":"p","trigger":{"segment":"NM1"}}"#,
    ));
    assert!(spec.is_ok(), "{spec:?}");
}
