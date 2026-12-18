//! A block: compiling it against the segments, and why it is refused.

use std::error::Error;

use serde_json::{Value, json};

use crate::spec::BlockPlace;
use crate::spec_load::{LoadedSpec, SpecError};

/// The spec `people`: loop `a` opens on `NM1`, which defines an entity, a name
/// and an id; `REF` defines a qualifier, a value and the composite `extra`;
/// `blocks.party` is `block`.
fn people(block: &Value) -> String {
    json!({"name": "people",
        "loops": {"a": {"trigger": {"segment": "NM1"}}},
        "segments": {
            "NM1": {"elements": {"1": {"name": "entity", "type": "ID"},
                "3": {"name": "name", "type": "AN"},
                "9": {"name": "id", "type": "AN"}}},
            "REF": {"elements": {"1": {"name": "qualifier", "type": "ID"},
                "2": {"name": "value", "type": "AN"},
                "4": {"name": "extra", "type": "AN", "composite": {
                    "1": {"name": "extra_code", "type": "ID"},
                    "2": {"name": "extra_value", "type": "AN"}}}}}},
        "blocks": {"party": block}})
    .to_string()
}

fn at(element: usize, component: Option<usize>) -> BlockPlace {
    BlockPlace { element, component }
}

/// The full text of the error `block` raises, checked to be a refusal of
/// `blocks.party` that chains no source.
fn refusal(block: Value) -> String {
    let err = LoadedSpec::from_json(&people(&block)).unwrap_err();
    assert!(
        matches!(&err, SpecError::BadBlock { key, .. } if key == "blocks.party"),
        "{err:?}"
    );
    assert!(err.source().is_none());
    err.to_string()
}

#[test]
fn a_block_compiles_against_the_segments() {
    let block = json!({
        "forms": {"NM1": {"entity_code": "1", "name": "3", "id": "9"}},
        "ids": {"segment": "REF", "qualifier": "1", "value": "4-2"},
        "roles": {"QC": {"name": "patient", "patient": true},
            "85": {"name": "billing_provider"}},
        "id_kinds": {"34": {"name": "ssn", "patient": true},
            "SY": {"name": "ssn", "patient": true}}});
    let loaded = LoadedSpec::from_json(&people(&block)).unwrap();
    let spec = &loaded.spec;
    assert_eq!(spec.blocks().len(), 1);
    let party = spec.block("party").unwrap();
    let form = party.form(b"NM1").unwrap();
    assert_eq!(form.place("id"), Some(at(9, None)));
    assert_eq!(party.form(b"N1"), None);
    assert_eq!(form.place("missing"), None);
    assert_eq!(party.ids.as_ref().unwrap().value, at(4, Some(2)));
    assert!(party.roles["QC"].patient);
    assert!(!party.roles["85"].patient);
    assert_eq!(party.id_kinds["34"].name, party.id_kinds["SY"].name);
    assert_eq!(spec.block("other"), None);
}

#[test]
fn a_spec_without_blocks_holds_none() {
    let loaded = LoadedSpec::from_json(
        r#"{"name": "plain", "loops": {"a": {"trigger": {"segment": "NM1"}}}}"#,
    )
    .unwrap();
    assert!(loaded.spec.blocks().is_empty());
}

#[test]
fn a_faulty_block_is_refused_with_its_text() {
    let undefined = |segment: &str, place: &str| {
        format!(
            "forms.{segment}.x names {place}, which segment \"{segment}\" does not define: \
             name one of its elements"
        )
    };
    let cases = [
        (
            json!({}),
            "it has no forms: give at least one segment under \"forms\"".into(),
        ),
        (
            json!({"XY1": {"name": "1"}}),
            "forms.XY1 names segment \"XY1\", which the spec does not define: define it \
             under \"segments\" or remove it"
                .into(),
        ),
        (json!({"NM1": {"x": "11"}}), undefined("NM1", "NM111")),
        (json!({"NM1": {"x": "3-2"}}), undefined("NM1", "NM103-2")),
        (json!({"REF": {"x": "4-3"}}), undefined("REF", "REF04-3")),
        (
            json!({"REF": {"x": "4"}}),
            "forms.REF.x names REF04, which is a composite: name one of its components, as \
             \"4-1\""
                .into(),
        ),
        (
            json!({"NM1": {"": "9"}}),
            "forms.NM1 has an empty name: give it a name".into(),
        ),
        // The first fault, by segment id, wins.
        (
            json!({"XY1": {"x": "1"}, "NM1": {"x": "11"}}),
            undefined("NM1", "NM111"),
        ),
    ];
    for (forms, text) in cases {
        assert_eq!(
            refusal(json!({"forms": forms})),
            format!("blocks.party: {text}")
        );
    }
}

#[test]
fn the_ids_and_the_code_names_are_refused() {
    let ids = |segment: &str, value: &str| {
        json!({"ids": {
            "segment": segment, "qualifier": "1", "value": value}})
    };
    let cases = [
        (
            ids("ZZ", "2"),
            "ids.segment names segment \"ZZ\", which the spec does not define: define it \
             under \"segments\" or remove it",
        ),
        (
            ids("REF", "4"),
            "ids.value names REF04, which is a composite: name one of its components, as \
             \"4-1\"",
        ),
        (
            ids("REF", "7"),
            "ids.value names REF07, which segment \"REF\" does not define: name one of its \
             elements",
        ),
        (
            json!({"roles": {"QC": {"name": ""}}}),
            "roles.QC has an empty name: give it a name",
        ),
        (
            json!({"id_kinds": {"XX": {"name": ""}}}),
            "id_kinds.XX has an empty name: give it a name",
        ),
    ];
    for (mut block, text) in cases {
        block["forms"] = json!({"NM1": {"id": "9"}});
        assert_eq!(refusal(block), format!("blocks.party: {text}"));
    }
}

#[test]
fn a_block_with_an_empty_name_is_refused() {
    let json = people(&json!({"forms": {"NM1": {"id": "9"}}})).replace("party", "");
    let text = LoadedSpec::from_json(&json).unwrap_err().to_string();
    assert_eq!(text, "blocks.: name has an empty name: give it a name");
}

/// The spec `people` with `blocks` as given and an occurrence `ref` on `REF`;
/// each `(name, block)` of `marks` puts that block on the occurrence `name`,
/// `a`'s trigger occurrence being `trigger`.
fn marked(blocks: &Value, marks: &[(&str, &str)]) -> String {
    let mut spec: Value = serde_json::from_str(&people(&json!({}))).unwrap();
    spec["blocks"] = blocks.clone();
    spec["loops"]["a"]["occurrences"] = json!({
        "trigger": {"segment": "NM1", "pos": 0},
        "ref": {"segment": "REF", "pos": 1}});
    for (name, block) in marks {
        spec["loops"]["a"]["occurrences"][name]["block"] = json!(block);
    }
    spec.to_string()
}

fn party() -> Value {
    json!({"party": {"forms": {"NM1": {"id": "9"}}}})
}

#[test]
fn an_occurrence_keeps_the_block_it_names() {
    let loaded = LoadedSpec::from_json(&marked(&party(), &[("trigger", "party")])).unwrap();
    let occurrences = &loaded.spec.loops[0].occurrences;
    let block = |name: &str| {
        occurrences
            .iter()
            .find(|o| o.name == name)
            .unwrap()
            .block
            .clone()
    };
    assert_eq!(block("trigger"), Some("party".to_string()));
    assert_eq!(block("ref"), None);
}

#[test]
fn an_occurrence_naming_an_unknown_block_is_refused() {
    let err = LoadedSpec::from_json(&marked(&party(), &[("trigger", "partie")])).unwrap_err();
    assert!(matches!(err, SpecError::BadOccurrence { .. }), "{err:?}");
    assert_eq!(
        err.to_string(),
        "loop \"a\" occurrence \"trigger\": its block \"partie\" is not one the spec declares: \
         name one of \"party\", or declare it under \"blocks\""
    );
}

#[test]
fn an_occurrence_naming_a_block_in_a_spec_without_blocks_is_refused() {
    let text = LoadedSpec::from_json(&marked(&json!({}), &[("trigger", "party")]))
        .unwrap_err()
        .to_string();
    assert!(
        text.ends_with(
            "its block \"party\" is not one the spec declares: declare it under \"blocks\""
        ),
        "{text}"
    );
}

#[test]
fn an_occurrence_on_a_segment_the_block_lacks_is_refused() {
    let text = LoadedSpec::from_json(&marked(&party(), &[("ref", "party")]))
        .unwrap_err()
        .to_string();
    assert_eq!(
        text,
        "loop \"a\" occurrence \"ref\": its block \"party\" has no form for segment \"REF\": \
         mark an occurrence of \"NM1\", or add the form to the block"
    );
}

#[test]
fn the_first_fault_across_the_sections_wins() {
    let ids = |place: &str| json!({"segment": "REF", "qualifier": place, "value": "2"});
    let ids_and_roles = json!({
        "forms": {"NM1": {"id": "9"}},
        "ids": ids("7"),
        "roles": {"QC": {"name": ""}}});
    assert_eq!(
        refusal(ids_and_roles),
        "blocks.party: ids.qualifier names REF07, which segment \"REF\" does not define: \
         name one of its elements"
    );
    let form_and_ids = json!({"forms": {"NM1": {"x": "11"}}, "ids": ids("7")});
    assert_eq!(
        refusal(form_and_ids),
        "blocks.party: forms.NM1.x names NM111, which segment \"NM1\" does not define: \
         name one of its elements"
    );
}
