//! Hierarchical levels over a small spec: `top` holds the levels `a`, `b`
//! under `a` and `c` under `b`, each opened by `LV` with its kind in `LV03`;
//! `LV01` is a level's id and `LV02` its parent pointer. `claim` sits under
//! `b` and under `c`, between levels.

use super::check_all;
use crate::check::hierarchy::Levels;
use crate::check::*;
use crate::spec::LoopId;
use crate::spec::test_support::two_parents;

const LEVELS: &str = r#"{"name":"h",
    "loops":{
        "top":{"trigger":{"segment":"ST"},"end":"SE"},
        "a":{"parent":"top","trigger":{"segment":"LV","where":{"3":"A"}}},
        "b":{"parent":"a","trigger":{"segment":"LV","where":{"3":"B"}}},
        "c":{"parent":"b","trigger":{"segment":"LV","where":{"3":"C"}}},
        "claim":{"parent":["b","c"],"trigger":{"segment":"CM"}}
    },
    "segments":{
        "LV":{"elements":{
            "1":{"name":"id","type":"AN"},
            "2":{"name":"parent","type":"AN"},
            "3":{"name":"kind","type":"ID"}
        },"hierarchy":{"id":1,"parent":2}},
        "CM":{"elements":{"1":{"name":"claim","type":"AN"}}}
    }
}"#;

fn levels() -> Spec {
    Spec::from_json(LEVELS).unwrap()
}

/// The hierarchy diagnostics of `input`, rendered.
fn hierarchy(spec: &Spec, input: &str) -> Vec<String> {
    check_all(spec, input)
        .iter()
        .filter(|diagnostic| diagnostic.rule.kind().starts_with("Hierarchy"))
        .map(ToString::to_string)
        .collect()
}

/// `body` inside one transaction: `ST` is segment #0.
fn wrapped(body: &str) -> String {
    format!("ST*1~{body}SE*9*1~")
}

fn out_of_sequence(found: &str, level: usize, opened_at: usize, at: (usize, &str)) -> String {
    let (segment, path) = at;
    format!(
        "SNIP 2 · LV01 is out of sequence: hierarchical levels count up from 1 within loop \"top\" opened at segment #{opened_at}, and this is level {level}: write {level} · segment #{segment}, element 1 · at {path} · datum \"{found}\""
    )
}

fn no_earlier_level(found: &str, under: (&str, usize, usize), at: (usize, &str)) -> String {
    let ((name, ordinal, opened_at), (segment, path)) = (under, at);
    format!(
        "SNIP 2 · LV02 names no earlier hierarchical level; the file's order nests this level under loop {name}#{ordinal} opened at segment #{opened_at}: write that level's id · segment #{segment}, element 2 · at {path} · datum \"{found}\""
    )
}

fn not_enclosing(found: &str, under: (&str, usize, usize), at: (usize, &str)) -> String {
    let ((name, ordinal, opened_at), (segment, path)) = (under, at);
    format!(
        "SNIP 2 · LV02 names an earlier hierarchical level, but not the one that encloses this level; the file's order nests it under loop {name}#{ordinal} opened at segment #{opened_at}: write that level's id, or move the level under the one it names · segment #{segment}, element 2 · at {path} · datum \"{found}\""
    )
}

#[test]
fn a_spec_without_levels_keeps_no_table() {
    assert!(Levels::new(&two_parents()).is_empty());
    let spec = Spec::builtin_835();
    let none = Levels::new(&spec);
    assert!((0..spec.loops().len()).all(|i| none.of(LoopId(i)).is_none()));
    let spec = levels();
    let declared = Levels::new(&spec);
    assert!(!declared.is_empty());
    assert!(declared.of(spec.loop_id("b").unwrap()).is_some());
    assert!(declared.of(spec.loop_id("claim").unwrap()).is_none());
}

#[test]
fn levels_are_checked_when_they_open() {
    let cases: Vec<(&str, &str, Vec<String>)> = vec![
        ("in_order", "LV*1**A~LV*2*1*B~LV*3*2*C~LV*4*1*B~", vec![]),
        ("leading_zeros", "LV*01**A~LV*2*01*B~", vec![]),
        (
            "pointer_to_no_earlier_level",
            "LV*1**A~LV*2*1*B~LV*3*9*C~",
            vec![no_earlier_level("9", ("b", 1, 2), (3, "top#1/a#1/b#1/c#1"))],
        ),
        (
            "pointer_to_a_closed_level",
            "LV*1**A~LV*2*1*B~LV*3*2*C~LV*4*1*B~LV*5*2*C~",
            vec![not_enclosing("2", ("b", 2, 4), (5, "top#1/a#1/b#2/c#2"))],
        ),
        (
            "pointer_to_an_open_ancestor_that_is_not_the_parent",
            "LV*1**A~LV*2*1*B~LV*3*1*C~",
            vec![not_enclosing("1", ("b", 1, 2), (3, "top#1/a#1/b#1/c#1"))],
        ),
        (
            "pointer_on_a_top_level",
            "LV*1**A~LV*2*1*B~LV*3*1*A~LV*4*3*B~",
            vec![
                "SNIP 2 · LV02 points to a parent, but this hierarchical level is a top level: no level encloses it; leave LV02 empty · segment #3, element 2 · at top#1/a#2 · datum \"1\"".to_string(),
            ],
        ),
        (
            "id_out_of_sequence",
            "LV*1**A~LV*2*1*B~LV*4*2*C~",
            vec![out_of_sequence("4", 3, 0, (3, "top#1/a#1/b#1/c#1"))],
        ),
        (
            "id_not_a_number",
            "LV*1**A~LV*X*1*B~LV*3*X*C~",
            vec![out_of_sequence("X", 2, 0, (2, "top#1/a#1/b#1"))],
        ),
        (
            "id_over_u64",
            "LV*1**A~LV*18446744073709551616*1*B~",
            vec![out_of_sequence("18446744073709551616", 2, 0, (2, "top#1/a#1/b#1"))],
        ),
        (
            "pointer_over_u64",
            "LV*1**A~LV*2*18446744073709551617*B~",
            vec![no_earlier_level("18446744073709551617", ("a", 1, 1), (2, "top#1/a#1/b#1"))],
        ),
        (
            "id_as_a_composite",
            "LV*1**A~LV*2:1*1*B~",
            vec![out_of_sequence("2:1", 2, 0, (2, "top#1/a#1/b#1"))],
        ),
        (
            "pointer_as_a_composite",
            "LV*1**A~LV*2*1:1*B~",
            vec![no_earlier_level("1:1", ("a", 1, 1), (2, "top#1/a#1/b#1"))],
        ),
        ("empty_id_and_empty_pointer", "LV*1**A~LV**1*B~LV*3**C~", vec![]),
        ("pointer_to_a_level_without_an_id", "LV*1**A~LV*2*1*C~", vec![]),
        (
            "claims_between_levels",
            "LV*1**A~LV*2*1*B~CM*X~LV*3*2*C~CM*Y~LV*4*1*B~CM*Z~",
            vec![],
        ),
    ];
    let spec = levels();
    for (name, body, expected) in cases {
        assert_eq!(hierarchy(&spec, &wrapped(body)), expected, "{name}");
    }
    let implicit = check_all(&spec, &wrapped("LV*1**A~LV*2*1*C~"));
    let implicit: Vec<_> = (implicit.iter())
        .filter(|diagnostic| diagnostic.rule.kind() == "ImplicitLoop")
        .collect();
    assert_eq!(implicit.len(), 1, "b opens implicitly to hold c");
}

#[test]
fn the_count_restarts_in_each_transaction() {
    let spec = levels();
    let first = "ST*1~LV*1**A~LV*2*1*B~SE*4*1~";
    let two_transactions_from_1 = format!("{first}ST*2~LV*1**A~LV*2*1*B~SE*4*2~");
    assert_eq!(
        hierarchy(&spec, &two_transactions_from_1),
        Vec::<String>::new()
    );
    let second_transaction_goes_on_counting = format!("{first}ST*2~LV*3**A~LV*4*3*B~SE*4*2~");
    assert_eq!(
        hierarchy(&spec, &second_transaction_goes_on_counting),
        vec![
            out_of_sequence("3", 1, 4, (5, "top#2/a#2")),
            out_of_sequence("4", 2, 4, (6, "top#2/a#2/b#2")),
        ]
    );
}

#[test]
fn level_copied_under_two_parents() {
    let json = LEVELS.replace(r#""c":{"parent":"b","#, r#""c":{"parent":["a","b"],"#);
    assert_ne!(json, LEVELS);
    let spec = Spec::from_json(&json).unwrap();
    assert_eq!(
        hierarchy(
            &spec,
            &wrapped("LV*1**A~LV*2*1*C~LV*3*1*B~LV*4*3*C~LV*5*1*C~")
        ),
        vec![not_enclosing("1", ("b", 1, 3), (5, "top#1/a#1/b#1/c#3"))]
    );
}
