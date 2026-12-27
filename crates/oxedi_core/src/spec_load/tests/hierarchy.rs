//! A segment's hierarchy: reading it, checking it and writing it back.

use std::error::Error;

use serde_json::{Value, json};

use crate::spec::Hierarchy;
use crate::spec_load::{HierarchyError, HierarchyRole, LoadedSpec, SpecError};

/// The spec `levels`: segment `LV` defines an id, a parent, a kind and the
/// composite `ref` and holds `hierarchy`; `CM` defines one element; one loop
/// `a` opens on `LV`.
fn levels(hierarchy: &Value) -> String {
    json!({"name": "levels",
        "loops": {"a": {"trigger": {"segment": "LV"}}},
        "segments": {
            "LV": {"elements": {
                "1": {"name": "id", "type": "AN"},
                "2": {"name": "parent", "type": "AN"},
                "3": {"name": "kind", "type": "ID"},
                "4": {"name": "ref", "type": "AN", "composite": {
                    "1": {"name": "ref_code", "type": "ID"},
                    "2": {"name": "ref_number", "type": "AN"}}}},
                "hierarchy": hierarchy},
            "CM": {"elements": {"1": {"name": "note", "type": "AN"}}}}})
    .to_string()
}

/// The full text of the error `hierarchy` raises, checked to be a refusal of
/// `LV`'s hierarchy that chains no source.
fn refusal(hierarchy: Value) -> String {
    let err = LoadedSpec::from_json(&levels(&hierarchy)).unwrap_err();
    assert!(
        matches!(&err, SpecError::BadHierarchy { segment, .. } if segment == "LV"),
        "{err:?}"
    );
    assert!(err.source().is_none());
    err.to_string()
}

#[test]
fn a_segment_declares_its_hierarchy() {
    let loaded = LoadedSpec::from_json(&levels(&json!({"id": 1, "parent": 2}))).unwrap();
    let spec = &loaded.spec;
    let declared = |child_code| {
        Some(Hierarchy {
            id: 1,
            parent: 2,
            child_code,
        })
    };
    assert_eq!(spec.hierarchy(b"LV"), declared(None));
    assert_eq!(spec.hierarchy(b"CM"), None);
    assert_eq!(spec.hierarchies().count(), 1);
    let written: Value = serde_json::from_str(&loaded.to_json().unwrap()).unwrap();
    assert_eq!(
        written["segments"]["LV"]["hierarchy"],
        json!({"id": 1, "parent": 2})
    );
    assert!(written["segments"]["CM"].get("hierarchy").is_none());

    let with_code = json!({"id": 1, "parent": 2, "child_code": 3});
    let loaded = LoadedSpec::from_json(&levels(&with_code)).unwrap();
    assert_eq!(loaded.spec.hierarchy(b"LV"), declared(Some(3)));
    let written: Value = serde_json::from_str(&loaded.to_json().unwrap()).unwrap();
    assert_eq!(written["segments"]["LV"]["hierarchy"], with_code);
}

#[test]
fn a_hierarchy_on_an_element_the_segment_lacks_is_refused() {
    assert_eq!(
        refusal(json!({"id": 1, "parent": 7})),
        "segment \"LV\" hierarchy: its parent pointer names element 7, which the segment does \
         not define: name one of its elements"
    );
    assert_eq!(
        refusal(json!({"id": 0, "parent": 2})),
        "segment \"LV\" hierarchy: its id names element 0, which the segment does not define: \
         name one of its elements"
    );
    assert_eq!(
        refusal(json!({"id": 1, "parent": 2, "child_code": 9})),
        "segment \"LV\" hierarchy: its child code names element 9, which the segment does not \
         define: name one of its elements"
    );
}

#[test]
fn a_hierarchy_on_a_composite_element_is_refused() {
    assert_eq!(
        refusal(json!({"id": 4, "parent": 2})),
        "segment \"LV\" hierarchy: its id names element 4, which is a composite: a hierarchical \
         level's id, parent pointer and child code are each one value, so name a simple element"
    );
    assert_eq!(
        refusal(json!({"id": 1, "parent": 4})),
        "segment \"LV\" hierarchy: its parent pointer names element 4, which is a composite: a \
         hierarchical level's id, parent pointer and child code are each one value, so name a \
         simple element"
    );
}

#[test]
fn a_hierarchy_on_one_element_is_refused() {
    assert_eq!(
        refusal(json!({"id": 2, "parent": 2})),
        "segment \"LV\" hierarchy: the id and the parent pointer are both element 2: name two \
         different elements"
    );
    assert_eq!(
        refusal(json!({"id": 1, "parent": 2, "child_code": 2})),
        "segment \"LV\" hierarchy: the parent pointer and the child code are both element 2: name \
         two different elements"
    );
}

#[test]
fn the_id_is_checked_before_the_parent() {
    let err = LoadedSpec::from_json(&levels(&json!({"id": 8, "parent": 9}))).unwrap_err();
    let SpecError::BadHierarchy { reason, .. } = err else {
        panic!("expected a hierarchy refusal, got {err:?}");
    };
    assert_eq!(
        reason,
        HierarchyError::UndefinedElement {
            role: HierarchyRole::Id,
            position: 8
        }
    );
}

#[test]
fn a_hierarchy_with_another_key_is_refused() {
    let err =
        LoadedSpec::from_json(&levels(&json!({"id": 1, "parent": 2, "child": 4}))).unwrap_err();
    let SpecError::Format { path, source } = &err else {
        panic!("expected a format error, got {err:?}");
    };
    assert_eq!(path, "segments.LV.hierarchy.child");
    assert_eq!(
        source.to_string(),
        "unknown field `child`, expected one of `id`, `parent`, `child_code`"
    );
}
