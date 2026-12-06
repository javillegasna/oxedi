//! A loop under several parents: one compiled copy per copy of each parent.

use crate::spec::test_support::{TWO_PARENTS, two_parents_claim, two_parents_json};
use crate::spec::*;
use crate::spec_load::*;

/// The spec `hl`: `top` holds `a`, `a` holds `b`, `b` holds `c`, and `claim`
/// sits under the parents `claim_parent` writes, holding `line`. `extra`
/// adds loops to the map.
fn hl(claim_parent: &str, extra: &str) -> String {
    format!(
        r#"{{"name":"hl","loops":{{
            "top":{{"trigger":{{"segment":"ST"}},"end":"SE"}},
            "a":{{"parent":"top","trigger":{{"segment":"HL","where":{{"3":"20"}}}}}},
            "b":{{"parent":"a","trigger":{{"segment":"HL","where":{{"3":"22"}}}}}},
            "c":{{"parent":"b","trigger":{{"segment":"HL","where":{{"3":"23"}}}}}},
            "claim":{{"parent":{claim_parent},"trigger":{{"segment":"CLM"}}}},
            "line":{{"parent":"claim","trigger":{{"segment":"LX"}}}}{extra}
        }}}}"#
    )
}

fn load_error(json: &str) -> SpecError {
    Spec::from_json(json).unwrap_err()
}

#[test]
fn a_loop_under_two_parents_compiles_to_one_copy_each_with_its_subtree() {
    let spec = Spec::from_json(&hl(r#"["b", "c"]"#, "")).unwrap();
    let names: Vec<&str> = spec.loops().iter().map(|def| def.name.as_str()).collect();
    assert_eq!(
        names,
        ["a", "b", "c", "claim", "claim", "line", "line", "top"]
    );
    assert_eq!(spec.get(LoopId(3)).parent, Some(LoopId(1)));
    assert_eq!(spec.get(LoopId(4)).parent, Some(LoopId(2)));
    assert_eq!(spec.get(LoopId(5)).parent, Some(LoopId(3)));
    assert_eq!(spec.get(LoopId(6)).parent, Some(LoopId(4)));
    assert!(spec.children(Some(LoopId(2))).contains(&LoopId(4)));
    assert_eq!(spec.loop_id("claim"), Some(LoopId(3)));
}

#[test]
fn a_parent_list_of_one_is_the_text() {
    let listed = LoadedSpec::from_json(&hl(r#"["b"]"#, "")).unwrap();
    let text = LoadedSpec::from_json(&hl(r#""b""#, "")).unwrap();
    assert_eq!(listed.spec.loops(), text.spec.loops());
    let parent = |loaded: &LoadedSpec| {
        let written: serde_json::Value = serde_json::from_str(&loaded.to_json().unwrap()).unwrap();
        written["loops"]["claim"]["parent"].clone()
    };
    assert_eq!(parent(&listed), serde_json::json!(["b"]));
    assert_eq!(parent(&text), serde_json::json!("b"));
}

#[test]
fn an_unknown_parent_in_a_list_is_named() {
    let err = load_error(&hl(r#"["b", "zz"]"#, ""));
    assert!(
        matches!(&err, SpecError::UnknownParent { loop_name, parent } if loop_name == "claim" && parent == "zz"),
        "{err:?}"
    );
    assert_eq!(
        err.to_string(),
        "loop \"claim\" names unknown parent \"zz\""
    );
}

#[test]
fn an_empty_or_repeated_parent_list_is_refused() {
    let empty = load_error(&hl("[]", ""));
    assert!(
        matches!(&empty, SpecError::BadList { key, problem: ListProblem::Empty, .. } if key == "parent"),
        "{empty:?}"
    );
    assert_eq!(
        empty.to_string(),
        "loop \"claim\" has an empty list at parent: write one parent as a text, or two or more as a list"
    );
    let repeated = load_error(&hl(r#"["b", "c", "b"]"#, ""));
    assert!(
        matches!(&repeated, SpecError::BadList { key, problem: ListProblem::Repeated { value }, .. } if key == "parent" && value == "b"),
        "{repeated:?}"
    );
    assert_eq!(
        repeated.to_string(),
        "loop \"claim\" lists \"b\" twice at parent: write each parent once"
    );
}

#[test]
fn a_cycle_through_a_parent_list_is_found() {
    let err = load_error(&hl(
        r#""b""#,
        r#","x":{"parent":["top","y"],"trigger":{"segment":"XX"}},
            "y":{"parent":"x","trigger":{"segment":"YY"}}"#,
    ));
    assert!(
        matches!(&err, SpecError::Cycle { members } if members == &["x", "y"]),
        "{err:?}"
    );
    assert_eq!(err.to_string(), "loops form a parent cycle: x -> y -> x");
}

#[test]
fn copies_past_the_limit_are_refused() {
    let level = |i: usize| {
        let parent = match i {
            1 => r#""top""#.to_string(),
            _ => format!(r#"["p{0}", "q{0}"]"#, i - 1),
        };
        format!(
            r#","p{i}":{{"parent":{parent},"trigger":{{"segment":"P{i}"}}}},"q{i}":{{"parent":{parent},"trigger":{{"segment":"Q{i}"}}}}"#
        )
    };
    let levels: String = (1..=12).map(level).collect();
    let err = load_error(&hl(r#""b""#, &levels));
    assert!(
        matches!(&err, SpecError::TooManyCopies { loop_name, limit: 4096 } if loop_name == "q11"),
        "{err:?}"
    );
}

#[test]
fn a_layer_that_names_a_loop_under_two_parents_reaches_every_copy() {
    let base = crate::spec::test_support::loaded(crate::spec::test_support::TWO_PARENTS);
    let layered = crate::spec::test_support::patched(&base, r#"{"loops":{"claim":{"max":2}}}"#);
    let maxima: Vec<_> = (layered.unwrap().loops().iter())
        .filter(|def| def.name == "claim")
        .map(|def| def.max)
        .collect();
    assert_eq!(maxima, [Some(2), Some(2)]);
}

#[test]
fn tables_on_every_level_around_a_loop_under_two_parents_refer_to_every_level() {
    // The claim under `b` sits under the subscribers' table only; the claim
    // under `c` sits under the patients' table too: the claims and the lines
    // refer to every table above either copy.
    let json = two_parents_json(
        r#","tables":{
        "subscribers":{"loops":["b"],"columns":{"id":{"segment":"BB","element":1}}},
        "patients":{"loops":["c"],"columns":{"id":{"segment":"CC","element":1}}},
        "claims":{"loops":["claim"],"columns":{"id":{"segment":"CM","element":1}}},
        "lines":{"loops":["line"],"columns":{"id":{"segment":"LN","element":1}}}}"#,
    );
    let spec = Spec::from_json(&json).unwrap();
    let names = |indices: &[usize]| -> Vec<&str> {
        (indices.iter())
            .map(|&index| spec.tables()[index].name.as_str())
            .collect()
    };
    let (claims, lines) = (spec.table("claims").unwrap(), spec.table("lines").unwrap());
    assert_eq!(
        names(&lines.ancestors),
        ["subscribers", "patients", "claims"]
    );
    assert_eq!(names(&claims.ancestors), ["subscribers", "patients"]);
    assert_eq!(names(lines.parent.as_slice()), ["claims"]);
    assert_eq!(names(claims.parent.as_slice()), ["patients"]);
}

#[test]
fn under_sets_the_usage_of_one_copy() {
    let json = two_parents_claim(r#""usage":"situational","under":{"c":{"usage":"required"}}"#);
    let spec = Spec::from_json(&json).unwrap();
    assert_eq!(spec.get(LoopId(3)).usage, Usage::Situational);
    assert_eq!(spec.get(LoopId(4)).usage, Usage::Required);
}

#[test]
fn under_sets_the_max_of_one_copy() {
    let spec = Spec::from_json(&two_parents_claim(r#""max":2,"under":{"c":{"max":1}}"#)).unwrap();
    assert_eq!(spec.get(LoopId(3)).max, Some(2));
    assert_eq!(spec.get(LoopId(4)).max, Some(1));
}

#[test]
fn under_names_a_parent_of_the_loop() {
    let error = load_error(&two_parents_claim(r#""under":{"zz":{"max":1}}"#));
    let problem = UnderProblem::NotAParent {
        key: "zz".into(),
        parents: vec!["b".into(), "c".into()],
    };
    assert!(
        matches!(&error, SpecError::BadUnder { loop_name, problem: found }
            if loop_name == "claim" && *found == problem),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        "loop \"claim\" sets \"under\" for \"zz\", which is not one of its parents \"b\", \"c\": \
         key \"under\" by a parent the transaction set gives the loop"
    );
}

#[test]
fn under_needs_several_parents() {
    let under = r#""under":{"claim":{"max":1}},"#;
    let line = TWO_PARENTS.replace(r#""line":{"#, &format!(r#""line":{{{under}"#));
    assert_eq!(
        load_error(&line).to_string(),
        "loop \"line\" has \"under\", but it sits under one parent, \"claim\": write \"usage\" \
         and \"max\" on the loop itself"
    );
    let top = TWO_PARENTS.replace(r#""top":{"#, &format!(r#""top":{{{under}"#));
    assert_eq!(
        load_error(&top).to_string(),
        "loop \"top\" has \"under\", but it is a top loop: write \"usage\" and \"max\" on the \
         loop itself"
    );
}

#[test]
fn under_max_is_not_zero() {
    let error = load_error(&two_parents_claim(r#""under":{"c":{"max":0}}"#));
    assert_eq!(
        error.to_string(),
        "loop \"claim\" has \"max\" 0 under \"c\"; a loop that may appear appears at least once"
    );
}

#[test]
fn a_guide_over_a_guide_merges_under_field_by_field() {
    let base = crate::spec::test_support::loaded(&two_parents_claim(
        r#""usage":"required","max":3,"under":{"c":{"usage":"situational"}}"#,
    ));
    let patch = r#"{"loops":{"claim":{"under":{"c":{"max":1}}}}}"#;
    let spec = crate::spec::test_support::patched(&base, patch).unwrap();
    // The copy under `b` keeps the loop's own; the one under `c` keeps the
    // first guide's usage and takes the second guide's max.
    assert_eq!(
        (spec.get(LoopId(3)).usage, spec.get(LoopId(3)).max),
        (Usage::Required, Some(3))
    );
    assert_eq!(
        (spec.get(LoopId(4)).usage, spec.get(LoopId(4)).max),
        (Usage::Situational, Some(1))
    );
}

#[test]
fn a_partial_or_empty_under_falls_back_to_the_loop() {
    let partial = two_parents_claim(r#""usage":"required","under":{"c":{"max":1}}"#);
    let spec = Spec::from_json(&partial).unwrap();
    assert_eq!(spec.get(LoopId(4)).usage, Usage::Required);
    assert_eq!(spec.get(LoopId(4)).max, Some(1));
    // An empty `under` says nothing, so it is accepted even on a loop with one parent.
    let empty = TWO_PARENTS.replace(r#""line":{"#, r#""line":{"under":{},"#);
    let spec = Spec::from_json(&empty).unwrap();
    assert!(
        spec.loops()
            .iter()
            .all(|def| def.usage == Usage::Situational)
    );
}

#[test]
fn copies_whose_weight_passes_the_limit_are_refused_under_the_loop_limit() {
    let level = |i: usize| {
        let parent = match i {
            1 => r#""top""#.to_string(),
            _ => format!(r#"["p{0}", "q{0}"]"#, i - 1),
        };
        format!(
            r#","p{i}":{{"parent":{parent},"trigger":{{"segment":"P{i}"}}}},"q{i}":{{"parent":{parent},"trigger":{{"segment":"Q{i}"}}}}"#
        )
    };
    let levels: String = (1..=6).map(level).collect();
    // 64 copies of a leaf whose trigger lists 5,000 codes: 254 loops, a
    // weight past 65,536.
    let codes: Vec<String> = (0..5_000).map(|code| format!(r#""{code}""#)).collect();
    let leaf = format!(
        r#","w":{{"parent":["p6","q6"],"trigger":{{"segment":"W","where":{{"1":[{}]}}}}}}"#,
        codes.join(",")
    );
    let err = load_error(&hl(r#""b""#, &format!("{levels}{leaf}")));
    assert!(
        matches!(&err, SpecError::CopiesTooLarge { loop_name, limit: 65_536 } if loop_name == "w"),
        "{err:?}"
    );
}

#[test]
fn every_built_in_loads_within_the_copy_limits() {
    for (transaction, version) in [
        ("835", Version::V5010),
        ("835", Version::V4010),
        ("837", Version::V5010),
    ] {
        let spec = &Builtin::find(transaction, version).unwrap().spec;
        assert!(!spec.loops().is_empty(), "{transaction} {version:?}");
    }
}
