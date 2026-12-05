//! A segment's syntax rules: reading, checking and writing them.

use serde_json::{Value, json};

use crate::spec::Spec;
use crate::spec::{SyntaxKind, SyntaxRule};
use crate::spec_load::{LoadedSpec, SpecError, SyntaxRuleError, read_syntax_rule};

/// A spec whose segment `AA` defines elements 1 to 7 and holds `syntax`.
fn spec_text(syntax: &Value) -> String {
    let elements: serde_json::Map<String, Value> = (1..=7)
        .map(|n| {
            (
                n.to_string(),
                json!({"name": format!("e{n}"), "type": "AN"}),
            )
        })
        .collect();
    json!({"name": "t",
        "loops": {"a": {"trigger": {"segment": "AA"}}},
        "segments": {"AA": {"elements": elements, "syntax": syntax}}})
    .to_string()
}

fn load(rules: &[&str]) -> Result<Spec, SpecError> {
    Spec::from_json(&spec_text(&json!(rules)))
}

/// The reason a rule list is refused, with the rule the error names.
fn refusal(rules: &[&str]) -> (String, SyntaxRuleError) {
    match load(rules) {
        Err(SpecError::BadSyntaxRule {
            segment,
            rule,
            reason,
        }) => {
            assert_eq!(segment, "AA");
            (rule, reason)
        }
        other => panic!("{rules:?}: expected a syntax rule refusal, got {other:?}"),
    }
}

#[test]
fn a_rule_of_each_kind_is_read() {
    let cases = [
        ("P0304", SyntaxKind::Paired, vec![3, 4]),
        ("R0203", SyntaxKind::Required, vec![2, 3]),
        ("E0607", SyntaxKind::Exclusion, vec![6, 7]),
        ("C0102", SyntaxKind::Conditional, vec![1, 2]),
        ("L010203", SyntaxKind::ListConditional, vec![1, 2, 3]),
        ("C0201", SyntaxKind::Conditional, vec![2, 1]),
        ("P0199", SyntaxKind::Paired, vec![1, 99]),
    ];
    for (text, kind, positions) in cases {
        assert_eq!(
            read_syntax_rule(text),
            Ok(SyntaxRule { kind, positions }),
            "{text:?}"
        );
    }
}

#[test]
fn a_badly_written_rule_is_refused() {
    let cases = [
        ("p0304", SyntaxRuleError::UnknownKind { letter: Some('p') }),
        ("X0304", SyntaxRuleError::UnknownKind { letter: Some('X') }),
        ("", SyntaxRuleError::UnknownKind { letter: None }),
        ("P03", SyntaxRuleError::TooFewPositions { count: 1 }),
        ("P", SyntaxRuleError::TooFewPositions { count: 0 }),
        ("P030", SyntaxRuleError::UnreadablePositions),
        ("P0003", SyntaxRuleError::UnreadablePositions),
        ("P03 04", SyntaxRuleError::UnreadablePositions),
        ("P03é4", SyntaxRuleError::UnreadablePositions),
        ("P0303", SyntaxRuleError::RepeatedPosition { position: 3 }),
        ("P030403", SyntaxRuleError::RepeatedPosition { position: 3 }),
    ];
    for (text, reason) in cases {
        assert_eq!(read_syntax_rule(text), Err(reason), "{text:?}");
    }
}

#[test]
fn a_rule_of_each_kind_compiles_into_the_segment() {
    let spec = load(&["P0304", "R0203", "E0607", "C0102", "L010203"]).unwrap();
    let rule = |kind, positions: &[usize]| SyntaxRule {
        kind,
        positions: positions.to_vec(),
    };
    assert_eq!(
        spec.segment(b"AA").unwrap().syntax,
        [
            rule(SyntaxKind::Paired, &[3, 4]),
            rule(SyntaxKind::Required, &[2, 3]),
            rule(SyntaxKind::Exclusion, &[6, 7]),
            rule(SyntaxKind::Conditional, &[1, 2]),
            rule(SyntaxKind::ListConditional, &[1, 2, 3]),
        ]
    );
}

#[test]
fn a_rule_naming_an_undefined_element_is_refused() {
    assert_eq!(
        refusal(&["P0399"]),
        (
            "P0399".to_string(),
            SyntaxRuleError::UndefinedElement { position: 99 }
        )
    );
}

#[test]
fn the_same_rule_twice_is_refused() {
    for kind in ["P", "R", "E"] {
        let (first, second) = (format!("{kind}0304"), format!("{kind}0403"));
        let (named, reason) = refusal(&[&first, &second]);
        assert_eq!((named, reason), (second, SyntaxRuleError::DuplicateRule));
    }
    for kind in ["C", "L"] {
        let (first, second) = (format!("{kind}0102"), format!("{kind}0201"));
        assert!(load(&[&first, &second]).is_ok(), "{kind}");
        let (_, reason) = refusal(&[&first, &first]);
        assert_eq!(reason, SyntaxRuleError::DuplicateRule);
    }
}

#[test]
fn an_empty_list_and_no_key_are_the_same() {
    let without = r#"{"name":"t","loops":{"a":{"trigger":{"segment":"AA"}}},
        "segments":{"AA":{"elements":{"1":{"name":"a","type":"AN"}}}}}"#;
    let with = without.replace(
        r#"{"1":{"name":"a","type":"AN"}}"#,
        r#"{"1":{"name":"a","type":"AN"}},"syntax":[]"#,
    );
    let (absent, empty) = (
        LoadedSpec::from_json(without).unwrap(),
        LoadedSpec::from_json(&with).unwrap(),
    );
    assert!(empty.spec.segment(b"AA").unwrap().syntax.is_empty());
    assert_eq!(absent.model, empty.model);
    assert!(!empty.to_json().unwrap().contains("syntax"));
}

#[test]
fn a_rule_list_is_written_back_as_read() {
    let text = spec_text(&json!(["P0403", "C0201"]));
    let written = LoadedSpec::from_json(&text).unwrap().to_json().unwrap();
    let value: Value = serde_json::from_str(&written).unwrap();
    assert_eq!(value["segments"]["AA"]["syntax"], json!(["P0403", "C0201"]));
}

#[test]
fn a_null_in_a_merge_patch_removes_a_segments_rules() {
    let loaded = LoadedSpec::from_json(&spec_text(&json!(["P0304", "R0203"]))).unwrap();
    let patched = loaded
        .merge_patch(r#"{"segments":{"AA":{"syntax":null}}}"#)
        .unwrap();
    assert!(patched.spec.segment(b"AA").unwrap().syntax.is_empty());
    assert!(!patched.to_json().unwrap().contains("syntax"));
}
