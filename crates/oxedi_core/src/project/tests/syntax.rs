//! A captured segment's syntax rules, tested on the elements it holds.

use serde_json::{Value, json};

use super::*;
use crate::diagnostic::Rule;
use crate::spec::SyntaxKind;

/// The five rules of `AA`, one of each kind.
const RULES: [&str; 5] = ["P01020405", "R0304", "E0506", "C0703", "L070506"];

/// A segment `AA` that keeps every rule of `RULES`.
const KEPT: &str = "AA*a*b*x:y*d*e**g";

/// A spec whose segment `AA` defines elements 1 to 7, element 3 a composite
/// of two optional components, and holds `syntax`.
fn spec_with(syntax: &[&str]) -> Spec {
    let element = |n: usize| {
        (
            n.to_string(),
            json!({"name": format!("e{n}"), "type": "AN"}),
        )
    };
    let composite = json!({"name": "e3", "type": "AN", "composite": {
        "1": {"name": "c1", "type": "AN"},
        "2": {"name": "c2", "type": "AN"}}});
    let elements: serde_json::Map<String, Value> = (1..=7)
        .map(|n| {
            if n == 3 {
                (n.to_string(), composite.clone())
            } else {
                element(n)
            }
        })
        .collect();
    let text = json!({"name": "t",
        "loops": {"a": {"trigger": {"segment": "AA"}}},
        "segments": {"AA": {"elements": elements, "syntax": syntax}}})
    .to_string();
    Spec::from_json(&text).unwrap()
}

/// The diagnostics of `KEPT` followed by `segment`, as the rule, element and
/// segment index of each.
fn broken(segment: &str) -> Vec<(Rule, Option<usize>, Option<usize>)> {
    let (_, diagnostics) = project(&spec_with(&RULES), &format!("{KEPT}~{segment}~"));
    diagnostics
        .into_iter()
        .map(|diagnostic| (diagnostic.rule, diagnostic.element, diagnostic.segment))
        .collect()
}

fn rule(kind: SyntaxKind, positions: &[usize], at_fault: &[usize]) -> Rule {
    Rule::SyntaxRuleBroken {
        segment_id: b"AA".to_vec(),
        kind,
        positions: positions.to_vec(),
        at_fault: at_fault.to_vec(),
    }
}

#[test]
fn a_broken_rule_of_each_kind_is_one_diagnostic() {
    let cases = [
        (
            "AA*a*b*x",
            rule(SyntaxKind::Paired, &[1, 2, 4, 5], &[4, 5]),
            4,
        ),
        ("AA******f", rule(SyntaxKind::Required, &[3, 4], &[]), 3),
        (
            "AA*a*b**d*e*f",
            rule(SyntaxKind::Exclusion, &[5, 6], &[5, 6]),
            5,
        ),
        (
            "AA*a*b**d*e**g",
            rule(SyntaxKind::Conditional, &[7, 3], &[3]),
            3,
        ),
        (
            "AA***x:y****g",
            rule(SyntaxKind::ListConditional, &[7, 5, 6], &[]),
            5,
        ),
    ];
    for (segment, expected, element) in cases {
        assert_eq!(
            broken(segment),
            vec![(expected, Some(element), Some(1))],
            "{segment}"
        );
    }
}

#[test]
fn a_kept_rule_reports_nothing() {
    for segment in [
        KEPT,
        // Every position of the pair group absent; `C` and `L` without
        // their condition.
        "AA***x",
        // One of the exclusion present, whatever else is.
        "AA*a*b**d*e",
        "AA***x***f",
        // The condition present with what it needs.
        "AA***x***f*g",
    ] {
        assert_eq!(broken(segment), vec![], "{segment}");
    }
}

#[test]
fn a_composite_with_one_part_counts_as_present() {
    assert_eq!(broken("AA***x"), vec![]);
    assert_eq!(broken("AA***:y"), vec![]);
}

#[test]
fn an_empty_composite_does_not() {
    assert_eq!(
        broken("AA***:"),
        vec![(rule(SyntaxKind::Required, &[3, 4], &[]), Some(3), Some(1))]
    );
}

#[test]
fn three_missing_partners_are_one_diagnostic() {
    assert_eq!(
        broken("AA*a**x"),
        vec![(
            rule(SyntaxKind::Paired, &[1, 2, 4, 5], &[2, 4, 5]),
            Some(2),
            Some(1)
        )]
    );
}

#[test]
fn a_segment_without_rules_reports_nothing_more() {
    let spec = spec_with(&[]);
    for segment in ["AA*a*b*x", "AA******f", "AA*a*b**d*e*f", "AA***x:y****g"] {
        let (_, diagnostics) = project(&spec, &format!("{segment}~"));
        assert_eq!(rendered(&diagnostics), Vec::<String>::new(), "{segment}");
    }
}

#[test]
fn a_segment_no_loop_captures_is_not_checked() {
    let element = |n: &str| json!({"name": n, "type": "AN"});
    let text = json!({"name": "t",
        "loops": {"a": {"trigger": {"segment": "AA", "where": {"1": "X"}}}},
        "segments": {"AA": {"syntax": ["R0203"], "elements": {
            "1": element("e1"), "2": element("e2"), "3": element("e3")}}}})
    .to_string();
    let spec = Spec::from_json(&text).unwrap();
    let broken_rules = |input: &str| {
        let (_, diagnostics) = project(&spec, input);
        diagnostics
            .iter()
            .filter(|d| matches!(d.rule, Rule::SyntaxRuleBroken { .. }))
            .count()
    };
    // The trigger opens a loop and breaks `R0203`; an `AA` without `X`
    // opens none and breaks it as well, but is not checked.
    assert_eq!(broken_rules("AA*X~"), 1);
    assert_eq!(broken_rules("AA*Y~"), 0);
}
