use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::{Value, from_value, json, to_value};

use crate::spec::{Sign, Spec, Usage, test_support};
use crate::spec_load::model::ELEMENT_MODEL_KEYS;
use crate::spec_load::{
    Builtin, ColumnModel, ElementEntryModel, ElementModel, ElementPosition, LoopModel,
    OccurrenceModel, QualifierModel, SegmentModel, SpecError, SpecModel, TermModel, TextOrList,
    TriggerModel,
};
use crate::value::{ElementType, TypeCodeError};
use crate::vocabulary::Pick;

fn minimal_loop() -> LoopModel {
    LoopModel {
        parent: None,
        trigger: TriggerModel {
            segment: "ST".into(),
            conditions: BTreeMap::new(),
        },
        occurrences: BTreeMap::new(),
        max: None,
        usage: Usage::Situational,
        under: BTreeMap::new(),
        end: None,
        control: None,
    }
}

fn json_of<T: Serialize>(model: &T) -> Value {
    to_value(model).unwrap()
}

fn paid(kind: ElementType) -> ElementModel {
    ElementModel {
        name: "paid".into(),
        kind,
        usage: Usage::Situational,
        min: None,
        max: None,
        codes: None,
        composite: BTreeMap::new(),
    }
}

#[test]
fn a_qualifier_writes_its_component_only_when_present() {
    let mut qualifier = QualifierModel {
        element: 1,
        component: None,
        codes: vec!["QC".into()],
    };
    assert_eq!(json_of(&qualifier), json!({"element":1,"codes":["QC"]}));
    qualifier.component = Some(2);
    assert_eq!(
        json_of(&qualifier),
        json!({"element":1,"component":2,"codes":["QC"]})
    );
}

#[test]
fn a_loop_model_writes_no_default_and_no_null() {
    let mut model = minimal_loop();
    assert_eq!(json_of(&model), json!({"trigger":{"segment":"ST"}}));
    model.usage = Usage::Required;
    assert_eq!(
        json_of(&model),
        json!({"trigger":{"segment":"ST"},"usage":"required"})
    );
}

#[test]
fn null_reads_as_absent_or_default() {
    let written =
        json!({"trigger":{"segment":"ST"},"parent":null,"end":null,"max":null,"usage":null});
    assert_eq!(from_value::<LoopModel>(written).unwrap(), minimal_loop());
    let written = json!({"segment":"NM1","pos":10,"usage":"situational","elements":{}});
    let occurrence = from_value::<OccurrenceModel>(written).unwrap();
    assert_eq!(json_of(&occurrence), json!({"segment":"NM1","pos":10}));
}

#[test]
fn an_occurrence_writes_its_block_back() {
    let mut spec: Value = serde_json::from_str(test_support::SPEC).unwrap();
    let loops = spec["loops"].as_object_mut().unwrap();
    let first = loops.values_mut().next().unwrap();
    let occurrence = first["occurrences"].as_object_mut().unwrap();
    occurrence.values_mut().next().unwrap()["block"] = json!("party");
    let written = SpecModel::from_json(&spec.to_string()).unwrap().to_json();
    assert_eq!(written.unwrap().matches("\"block\": \"party\"").count(), 1);
    let fallback = Builtin::fallback().model().unwrap().to_json().unwrap();
    assert!(!fallback.contains("\"block\":"), "{fallback}");
}

#[test]
fn an_r_scale_is_written_only_when_not_the_default() {
    let r = |scale| ElementType::R { scale };
    for (kind, written) in [
        (r(4), json!({"name":"paid","type":"R","scale":4})),
        (r(2), json!({"name":"paid","type":"R"})),
        (ElementType::N(2), json!({"name":"paid","type":"N2"})),
    ] {
        let model = paid(kind);
        assert_eq!(json_of(&model), written);
        assert_eq!(from_value::<ElementModel>(written).unwrap(), model);
    }
    let written = json!({"name":"paid","type":"R","scale":2,"usage":"situational"});
    assert_eq!(from_value::<ElementModel>(written).unwrap(), paid(r(2)));
}

#[test]
fn an_element_usage_is_a_word_and_situational_is_left_out() {
    let required = from_value::<ElementModel>(json!({"name":"a","type":"ID","usage":"required"}));
    assert_eq!(required.unwrap().usage, Usage::Required);
    assert_eq!(json_of(&paid(ElementType::An)).get("usage"), None);
    let old = from_value::<ElementModel>(json!({"name":"a","type":"ID","required":true}));
    let found = old.unwrap_err().to_string();
    assert!(found.starts_with("unknown field `required`"), "{found}");
}

#[test]
fn a_type_the_loader_refuses_is_refused_with_its_text() {
    let refused = from_value::<ElementModel>(json!({"name":"x","type":"AN","scale":2}));
    let expected = TypeCodeError::ScaleWithoutR { kind: "AN".into() }.to_string();
    let found = refused.unwrap_err().to_string();
    assert!(found.starts_with(&expected), "{found}");
}

#[test]
fn an_element_codes_list_is_kept_as_written() {
    let mut model = paid(ElementType::Id);
    model.codes = Some(vec![]);
    let written = json!({"name":"paid","type":"ID","codes":[]});
    assert_eq!(json_of(&model), written);
    assert_eq!(from_value::<ElementModel>(written).unwrap(), model);
    model.codes = None;
    assert_eq!(json_of(&model), json!({"name":"paid","type":"ID"}));
}

#[test]
fn an_unknown_key_is_refused() {
    assert!(from_value::<LoopModel>(json!({"trigger":{"segment":"ST"},"colour":1})).is_err());
    let occurrence = json!({"segment":"NM1","pos":10,"colour":1});
    assert!(from_value::<OccurrenceModel>(occurrence).is_err());
    assert!(from_value::<ElementModel>(json!({"name":"paid","type":"ID","colour":1})).is_err());
}

#[test]
fn a_written_pick_first_is_kept() {
    let mut column = ColumnModel {
        loop_name: None,
        segment: None,
        conditions: BTreeMap::new(),
        occurrence: Some("clp".into()),
        pick: Some(Pick::First),
        element: Some(4),
        component: None,
        group_element: None,
        segment_index: false,
        phi: None,
    };
    let written = json!({"occurrence":"clp","pick":"first","element":4});
    assert_eq!(json_of(&column), written);
    assert_eq!(from_value::<ColumnModel>(written).unwrap(), column);
    column.pick = None;
    let unpicked = json!({"occurrence":"clp","element":4});
    assert_eq!(json_of(&column), unpicked);
    assert_eq!(from_value::<ColumnModel>(unpicked).unwrap(), column);
}

#[test]
fn a_trigger_and_occurrence_write_their_position_keys() {
    let mut model = minimal_loop();
    model.trigger.segment = "NM1".into();
    model
        .trigger
        .conditions
        .insert(1, TextOrList::Text("QC".into()));
    let entry = |codes: &[&str]| ElementEntryModel {
        usage: None,
        min: None,
        max: None,
        codes: Some(codes.iter().map(ToString::to_string).collect()),
    };
    let elements = BTreeMap::from([
        (
            ElementPosition {
                element: 1,
                component: None,
            },
            entry(&["QC", "IL"]),
        ),
        (
            ElementPosition {
                element: 3,
                component: Some(2),
            },
            entry(&["A"]),
        ),
    ]);
    let occurrence = OccurrenceModel {
        segment: "NM1".into(),
        pos: 0,
        block: None,
        usage: Usage::Situational,
        max: None,
        qualifier: None,
        elements,
    };
    model.occurrences.insert("nm1".into(), occurrence);
    let written = json!({
        "trigger": {"segment": "NM1", "where": {"1": "QC"}},
        "occurrences": {"nm1": {
            "segment": "NM1", "pos": 0, "elements": {"1": {"codes": ["QC", "IL"]}, "3-2": {"codes": ["A"]}}
        }}
    });
    assert_eq!(json_of(&model), written);
    assert_eq!(from_value::<LoopModel>(written).unwrap(), model);
}

#[test]
fn a_segment_writes_its_element_and_component_keys() {
    let named = |kind, name: &str| ElementModel {
        name: name.into(),
        ..paid(kind)
    };
    let mut procedure = named(ElementType::An, "procedure");
    procedure
        .composite
        .insert(2, named(ElementType::An, "code"));
    let model = SegmentModel {
        elements: BTreeMap::from([(1, named(ElementType::Id, "qualifier")), (4, procedure)]),
        syntax: Vec::new(),
        hierarchy: None,
    };
    let written = json!({"elements": {
        "1": {"name": "qualifier", "type": "ID"},
        "4": {"name": "procedure", "type": "AN",
              "composite": {"2": {"name": "code", "type": "AN"}}}
    }});
    assert_eq!(json_of(&model), written);
    assert_eq!(from_value::<SegmentModel>(written).unwrap(), model);
}

#[test]
fn a_term_sign_is_written_only_when_minus() {
    let plain = json!({"occurrence":"clp","elements":[4]});
    for written in [
        json!({"occurrence":"clp","elements":[4],"sign":null}),
        json!({"occurrence":"clp","elements":[4],"sign":"+"}),
        plain.clone(),
    ] {
        let term = from_value::<TermModel>(written).unwrap();
        assert_eq!(term.sign, Sign::Plus);
        assert_eq!(json_of(&term), plain);
    }
    let minus = json!({"occurrence":"clp","elements":[4],"sign":"-"});
    let term = from_value::<TermModel>(minus.clone()).unwrap();
    assert_eq!(term.sign, Sign::Minus);
    assert_eq!(json_of(&term), minus);
}

#[test]
fn every_shipped_spec_reads_into_its_model() {
    let models: Vec<SpecModel> = Builtin::all()
        .iter()
        .map(|builtin| builtin.model().unwrap())
        .chain([SpecModel::from_json(test_support::SPEC).unwrap()])
        .collect();
    assert_eq!(models.len(), 4);
    for (model, name) in models.iter().zip(["835", "835", "837", "t"]) {
        assert_eq!(model.name, name);
    }
}

#[test]
fn a_model_the_loader_refuses_fails_with_its_text() {
    let mut model = SpecModel::from_json(test_support::SPEC).unwrap();
    model.loops.get_mut("head").unwrap().max = Some(0);
    assert_eq!(
        model.compile().unwrap_err().to_string(),
        "loop \"head\" has \"max\" 0; a loop that may appear appears at least once"
    );
}

#[test]
fn a_built_model_loads() {
    let mut first = minimal_loop();
    first.occurrences.insert(
        "st".into(),
        OccurrenceModel {
            segment: "ST".into(),
            pos: 0,
            block: None,
            usage: Usage::Situational,
            max: None,
            qualifier: None,
            elements: BTreeMap::new(),
        },
    );
    let model = SpecModel {
        name: "built".into(),
        version: None,
        loops: BTreeMap::from([("st".into(), first)]),
        segments: BTreeMap::new(),
        blocks: BTreeMap::new(),
        tables: BTreeMap::new(),
        balancing: BTreeMap::new(),
        default_table: None,
    };
    let spec = model.compile().unwrap();
    assert!(spec.loop_id("st").is_some());
    let written = json!({"name":"built","loops":{"st":{"trigger":{"segment":"ST"},
        "occurrences":{"st":{"segment":"ST","pos":0}}}}});
    assert_eq!(
        serde_json::from_str::<Value>(&model.to_json().unwrap()).unwrap(),
        written
    );
}

#[test]
fn a_position_key_the_loader_refuses_is_refused_naming_the_map() {
    type Read = Box<dyn Fn(&str) -> String>;
    let reads: [(Read, &str); 4] = [
        (
            Box::new(|key| {
                from_value::<TriggerModel>(json!({"segment":"CLP","where":{key:"X"}}))
                    .unwrap_err()
                    .to_string()
            }),
            "trigger \"where\"",
        ),
        (
            Box::new(|key| {
                from_value::<ColumnModel>(json!({"segment":"CLP","where":{key:"X"},"element":1}))
                    .unwrap_err()
                    .to_string()
            }),
            "column \"where\"",
        ),
        (
            Box::new(|key| {
                from_value::<SegmentModel>(json!({"elements":{key:{"name":"a","type":"AN"}}}))
                    .unwrap_err()
                    .to_string()
            }),
            "segment \"elements\"",
        ),
        (
            Box::new(|key| {
                let component = json!({key:{"name":"b","type":"AN"}});
                let element = json!({"name":"a","type":"AN","composite":component});
                from_value::<SegmentModel>(json!({"elements":{"1":element}}))
                    .unwrap_err()
                    .to_string()
            }),
            "element \"composite\"",
        ),
    ];
    for key in ["0", "01", "+1", "x"] {
        for (read, map) in &reads {
            assert_eq!(
                read(key),
                format!(
                    "{map} key {key:?} is not a position: positions are 1-based integers written in canonical form"
                )
            );
        }
    }
    let trigger = from_value::<TriggerModel>(json!({"segment":"CLP","where":{"10":"X"}}));
    assert_eq!(
        trigger.unwrap().conditions,
        BTreeMap::from([(10, TextOrList::Text("X".to_string()))])
    );
    let segment = from_value::<SegmentModel>(json!({"elements":{"12":{"name":"a","type":"AN"}}}));
    assert_eq!(
        segment
            .unwrap()
            .elements
            .keys()
            .copied()
            .collect::<Vec<_>>(),
        vec![12]
    );
}

#[test]
fn an_unknown_segment_key_is_refused_with_the_keys_it_takes() {
    let err = from_value::<SegmentModel>(json!({"elements": {}, "rules": []})).unwrap_err();
    assert_eq!(
        err.to_string(),
        "unknown field `rules`, expected one of `elements`, `syntax`, `hierarchy`"
    );
}

#[test]
fn an_unknown_element_key_is_refused_with_the_keys_it_takes() {
    let component = json!({"1":{"name":"b","type":"AN","colour":1}});
    let element = json!({"name":"a","type":"AN","composite":component});
    let reads = [
        (
            "sclae",
            from_value::<ElementModel>(json!({"name":"paid","type":"R","sclae":4})),
        ),
        (
            "requird",
            from_value::<ElementModel>(json!({"name":"paid","type":"AN","requird":true})),
        ),
        ("colour", {
            let segment = from_value::<SegmentModel>(json!({"elements":{"1":element}}));
            segment.map(|model| model.elements[&1].clone())
        }),
    ];
    for (key, read) in reads {
        assert_eq!(
            read.unwrap_err().to_string(),
            format!(
                "unknown field `{key}`, expected one of `name`, `type`, `scale`, `usage`, `min`, `max`, `codes`, `composite`"
            )
        );
    }
}

#[test]
fn a_model_read_names_the_path_to_the_refused_value() {
    let source = r#"{"name":"t","loops":{"A":{"trigger":{"segment":"AA"},
        "occurrences":{"o":{"segment":"AA","pos":0,"usage":"often"}}}}}"#;
    let err = SpecModel::from_json(source).unwrap_err();
    let SpecError::Format { path, .. } = &err else {
        panic!("expected a format error, found {err:?}");
    };
    assert_eq!(path, "loops.A.occurrences.o.usage");
}

#[test]
fn a_model_compiles_like_its_json() {
    let compiled = SpecModel::from_json(test_support::SPEC)
        .unwrap()
        .compile()
        .unwrap();
    let loaded = Spec::from_json(test_support::SPEC).unwrap();
    assert_eq!(compiled.loops(), loaded.loops());
    assert_eq!(compiled.tables(), loaded.tables());
}

#[test]
fn a_model_read_refuses_like_the_loader() {
    let bad_usage = r#"{"name":"t","loops":{"A.b":{"trigger":{"segment":"AA"},"usage":"often"}}}"#;
    let err = SpecModel::from_json(bad_usage).unwrap_err();
    assert_eq!(
        err.to_string(),
        Spec::from_json(bad_usage).unwrap_err().to_string()
    );
    assert!(
        matches!(&err, SpecError::Format { path, .. } if path == "loops.\"A.b\".usage"),
        "{err:?}"
    );
    let unknown_key = r#"{"name":"t","loops":{},"x":1}"#;
    assert_eq!(
        SpecModel::from_json(unknown_key).unwrap_err().to_string(),
        Spec::from_json(unknown_key).unwrap_err().to_string()
    );
}

#[test]
fn the_element_model_lists_every_key_it_writes() {
    let element = ElementModel {
        name: "amount".into(),
        kind: ElementType::R { scale: 4 },
        usage: Usage::Required,
        min: Some(1),
        max: Some(9),
        codes: Some(vec!["A".into()]),
        composite: BTreeMap::from([(1, paid(ElementType::An))]),
    };
    let value = json_of(&element);
    let written: BTreeSet<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let listed: BTreeSet<&str> = ELEMENT_MODEL_KEYS.iter().copied().collect();
    assert_eq!(listed, written);
    assert_eq!(ELEMENT_MODEL_KEYS.len(), written.len());
}

const PARTY: &str = r#"{"name":"t","loops":{},"blocks":{"party":{
    "forms":{"NM1":{"entity_code":"1","name":"3","first_name":"4","id_qualifier":"8","id":"9"},
             "N1":{"entity_code":"1","name":"2","id_qualifier":"3","id":"4"}},
    "ids":{"segment":"REF","qualifier":"1","value":"2"},
    "roles":{"QC":{"name":"patient","patient":true},"85":{"name":"billing_provider"}},
    "id_kinds":{"XX":{"name":"npi"},"SY":{"name":"ssn","patient":true}}}}}"#;

#[test]
fn a_block_reads_its_forms_ids_roles_and_kinds() {
    let model = SpecModel::from_json(PARTY).unwrap();
    let party = &model.blocks["party"];
    assert_eq!(
        party.forms["NM1"]["id"],
        ElementPosition {
            element: 9,
            component: None
        }
    );
    assert!(party.roles["QC"].patient);
    assert!(!party.roles["85"].patient);
    assert_eq!(party.ids.as_ref().unwrap().segment, "REF");
    assert!(party.id_kinds["SY"].patient);
}

#[test]
fn a_block_writes_back_as_it_was_read() {
    let model = SpecModel::from_json(PARTY).unwrap();
    let text = model.to_json().unwrap();
    assert!(!text.contains("\"patient\": false"), "{text}");
    assert_eq!(SpecModel::from_json(&text).unwrap(), model);
}

#[test]
fn a_spec_without_blocks_writes_no_blocks_key() {
    let model = SpecModel::from_json(r#"{"name":"t","loops":{}}"#).unwrap();
    assert!(!model.to_json().unwrap().contains("\"blocks\""));
}

#[test]
fn a_block_with_an_unknown_key_is_refused_at_its_path() {
    let source = r#"{"name":"t","loops":{},"blocks":{"party":{"forms":{},"shape":1}}}"#;
    let err = SpecModel::from_json(source).unwrap_err();
    assert!(matches!(err, SpecError::Format { .. }), "{err:?}");
    assert!(err.to_string().contains("blocks.party"), "{err}");
}

#[test]
fn a_block_without_forms_is_refused() {
    let source = r#"{"name":"t","loops":{},"blocks":{"party":{}}}"#;
    let err = SpecModel::from_json(source).unwrap_err();
    assert!(matches!(err, SpecError::Format { .. }), "{err:?}");
    assert!(err.to_string().contains("forms"), "{err}");
}
