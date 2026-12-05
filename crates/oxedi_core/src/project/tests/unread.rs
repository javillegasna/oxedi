//! Elements no column reads are validated without keeping their value; their
//! diagnostics must not depend on whether a column reads them.

use super::{SPEC, delimiters, project, rendered, spec};
use crate::project::*;
use proptest::prelude::*;

/// The test spec without its tables, so no column reads any element.
fn spec_without_tables() -> Spec {
    without_tables(SPEC)
}

/// `json` compiled without its tables.
fn without_tables(json: &str) -> Spec {
    let mut json: serde_json::Value = serde_json::from_str(json).unwrap();
    json.as_object_mut().unwrap().remove("tables");
    Spec::from_json(&json.to_string()).unwrap()
}

/// One element's read flag, then its components' as `(position, read)`.
type Flags = (usize, bool, Vec<(usize, bool)>);

/// The read flags of `id`'s element checks, by element position.
fn flags(projector: &Projector<'_>, id: &[u8]) -> Vec<Flags> {
    projector
        .checks
        .get(id)
        .elements
        .iter()
        .map(|plan| {
            let components: Vec<_> = plan
                .leaves
                .iter()
                .filter_map(|leaf| Some((leaf.component?, leaf.read)))
                .collect();
            let whole = plan
                .leaves
                .iter()
                .any(|leaf| leaf.component.is_none() && leaf.read);
            (plan.position, whole, components)
        })
        .collect()
}

#[test]
fn read_flags_follow_the_columns_of_every_table() {
    let spec = spec();
    let projector = Projector::new(&spec, &delimiters());
    assert_eq!(
        flags(&projector, b"CL"),
        vec![
            (1, true, vec![]),
            (2, true, vec![]),
            (3, true, vec![]),
            // A composite read whole is read through its components only.
            (4, false, vec![(1, false), (2, true)]),
        ]
    );
    assert_eq!(
        flags(&projector, b"DT"),
        vec![(1, false, vec![]), (2, true, vec![]), (3, true, vec![])]
    );
    // `AJ` repeats groups of two from element 2: offsets 0 and 1 read every
    // group's elements, and element 1 is read by its own column.
    assert_eq!(
        flags(&projector, b"AJ"),
        vec![
            (1, true, vec![]),
            (2, true, vec![]),
            (3, true, vec![]),
            (4, true, vec![]),
            (5, true, vec![]),
        ]
    );
    assert_eq!(flags(&projector, b"HD"), vec![(1, true, vec![])]);

    let bare = spec_without_tables();
    let projector = Projector::new(&bare, &delimiters());
    assert_eq!(
        flags(&projector, b"CL"),
        vec![
            (1, false, vec![]),
            (2, false, vec![]),
            (3, false, vec![]),
            (4, false, vec![(1, false), (2, false)]),
        ]
    );
}

#[test]
fn unread_elements_raise_the_same_diagnostics_as_read_ones() {
    let input = "HD*TOOLONGBATCH~\
        CL*C1*12.345.6*123*HCPC:TOOLONGCODE:X~\
        DT**20240230*2460~DT*150*2024022*1261~\
        AJ**R1*1.2.3*R2*-~\
        LN*1~DT*X*abcdefgh*12~AJ*CO*R*-5.5~\
        CL**-~TR~";
    let (_, read) = project(&spec(), input);
    let (_, unread) = project(&spec_without_tables(), input);
    assert!(read.len() >= 10, "{:#?}", rendered(&read));
    assert_eq!(rendered(&unread), rendered(&read));
    assert_eq!(unread, read);
}

proptest! {
    #[test]
    fn diagnostics_do_not_depend_on_what_columns_read(
        values in proptest::collection::vec(
            proptest::collection::vec(
                proptest::sample::select(b"019-.:AZ".to_vec()),
                0..10,
            ),
            12,
        ),
    ) {
        let text: Vec<String> = values
            .iter()
            .map(|value| String::from_utf8(value.clone()).unwrap())
            .collect();
        let input = format!(
            "HD*{}~CL*{}*{}*{}*{}~DT*{}*{}*{}~AJ*{}*{}*{}*{}~TR~",
            text[0], text[1], text[2], text[3], text[4], text[5], text[6], text[7],
            text[8], text[9], text[10], text[11],
        );
        let (_, read) = project(&spec(), &input);
        let (_, unread) = project(&spec_without_tables(), &input);
        prop_assert_eq!(unread, read);
    }
}

/// Every element type with lengths bounded on both sides: `NA` holds `N0` to
/// `N9`, `RS` holds `R` at scales 0, 3, 18 and the default, `CP` is a
/// composite of typed components and `TX` holds `AN`, `ID`, `DT` and `TM`.
/// Each segment has a table that reads every element and component, so the
/// full spec parses every value and the spec without tables only validates.
const TYPED_SPEC: &str = r#"{"name":"typed",
    "loops":{"head":{"trigger":{"segment":"HD"},"occurrences":{"hd":{"segment":"HD","pos":0},"na":{"segment":"NA","pos":1},"rs":{"segment":"RS","pos":2},"cp":{"segment":"CP","pos":3},"tx":{"segment":"TX","pos":4}},"end":"TR"}},
    "segments":{
        "NA":{"elements":{
            "1":{"name":"n0","type":"N0","min":2,"max":4},
            "2":{"name":"n1","type":"N1","min":2,"max":4},
            "3":{"name":"n2","type":"N2","min":2,"max":4},
            "4":{"name":"n3","type":"N3","min":2,"max":4},
            "5":{"name":"n4","type":"N4","min":2,"max":4},
            "6":{"name":"n5","type":"N5","min":2,"max":4},
            "7":{"name":"n6","type":"N6","min":2,"max":4},
            "8":{"name":"n7","type":"N7","min":2,"max":4},
            "9":{"name":"n8","type":"N8","min":2,"max":4},
            "10":{"name":"n9","type":"N9","min":2,"max":4}
        }},
        "RS":{"elements":{
            "1":{"name":"r0","type":"R","scale":0,"min":2,"max":4},
            "2":{"name":"r3","type":"R","scale":3,"min":2,"max":4},
            "3":{"name":"r18","type":"R","scale":18,"min":2,"max":4},
            "4":{"name":"r","type":"R","min":2,"max":4}
        }},
        "CP":{"elements":{
            "1":{"name":"mix","type":"AN","composite":{
                "1":{"name":"code","type":"ID","usage":"required","min":2,"max":3},
                "2":{"name":"count","type":"N2","min":2,"max":4},
                "3":{"name":"amount","type":"R","scale":3,"min":2,"max":4},
                "4":{"name":"day","type":"DT"},
                "5":{"name":"time","type":"TM"},
                "6":{"name":"note","type":"AN","min":2,"max":4}
            }}
        }},
        "TX":{"elements":{
            "1":{"name":"text","type":"AN","usage":"required","min":2,"max":4},
            "2":{"name":"code","type":"ID","min":2,"max":4},
            "3":{"name":"day","type":"DT","min":6,"max":8},
            "4":{"name":"time","type":"TM","min":4,"max":6}
        }}
    },
    "tables":{
        "na":{"loops":["head"],"segment":"NA","columns":{
            "n0":{"element":1},"n1":{"element":2},"n2":{"element":3},"n3":{"element":4},
            "n4":{"element":5},"n5":{"element":6},"n6":{"element":7},"n7":{"element":8},
            "n8":{"element":9},"n9":{"element":10}
        }},
        "rs":{"loops":["head"],"segment":"RS","columns":{
            "r0":{"element":1},"r3":{"element":2},"r18":{"element":3},"r":{"element":4}
        }},
        "cp":{"loops":["head"],"segment":"CP","columns":{
            "code":{"element":1,"component":1},"count":{"element":1,"component":2},
            "amount":{"element":1,"component":3},"day":{"element":1,"component":4},
            "time":{"element":1,"component":5},"note":{"element":1,"component":6}
        }},
        "tx":{"loops":["head"],"segment":"TX","columns":{
            "text":{"element":1},"code":{"element":2},"day":{"element":3},"time":{"element":4}
        }}
    }
}"#;

/// Projects `input` with the spec read by its tables and without them,
/// asserts both give the same diagnostics, and returns them.
fn parity(spec_json: &str, input: &str) -> Vec<Diagnostic> {
    let read_spec = Spec::from_json(spec_json).unwrap();
    let bare = without_tables(spec_json);
    let (_, read) = project(&read_spec, input);
    let (_, unread) = project(&bare, input);
    assert_eq!(rendered(&unread), rendered(&read));
    assert_eq!(unread, read);
    read
}

/// Each diagnostic's rule kind, element and component position.
fn kinds(diagnostics: &[Diagnostic]) -> Vec<(&'static str, Option<usize>, Option<usize>)> {
    diagnostics
        .iter()
        .map(|d| (d.rule.kind(), d.element, d.component))
        .collect()
}

#[test]
fn the_typed_spec_reads_every_element_and_its_bare_copy_none() {
    let read_spec = Spec::from_json(TYPED_SPEC).unwrap();
    let projector = Projector::new(&read_spec, &delimiters());
    let bare = without_tables(TYPED_SPEC);
    let unread = Projector::new(&bare, &delimiters());
    // A composite's own flag does not matter: its components are checked one
    // by one, each with its own flag.
    let leaves_read = |(_, read, components): &Flags| {
        if components.is_empty() {
            *read
        } else {
            components.iter().all(|&(_, r)| r)
        }
    };
    for id in [&b"NA"[..], b"RS", b"CP", b"TX"] {
        let read_flags = flags(&projector, id);
        assert!(read_flags.iter().all(leaves_read), "{id:?}: {read_flags:?}");
        let unread_flags = flags(&unread, id);
        assert!(
            unread_flags
                .iter()
                .all(|(_, read, components)| !*read && components.iter().all(|&(_, r)| !r)),
            "{id:?}: {unread_flags:?}"
        );
    }
}

#[test]
fn implied_decimals_n0_to_n9_raise_the_same_diagnostics_read_or_unread() {
    // Per row: at min (2 digits), at max (4 digits, sign not counted), one
    // short, one long, then type mismatches.
    let input = "HD~\
        NA*12*-12*1234*-1234*01*99*1000*-9999*10*42~\
        NA*1*-1*12345*-12345*0*123456*7*-1*99999*5~\
        NA*1.2*+12*1 2*A*-*12-*--1*.5*1:2*ZZ~\
        TR~";
    let diagnostics = parity(TYPED_SPEC, input);
    let found = kinds(&diagnostics);
    assert_eq!(
        found
            .iter()
            .filter(|(kind, ..)| *kind == "LengthOutOfRange")
            .count(),
        10
    );
    assert_eq!(
        found
            .iter()
            .filter(|(kind, ..)| *kind == "TypeMismatch")
            .count(),
        10
    );
    assert_eq!(found.len(), 20, "{:#?}", rendered(&diagnostics));
}

#[test]
fn r_with_a_custom_scale_raises_the_same_diagnostics_read_or_unread() {
    // Scale 0 refuses any fraction digit, scale 3 refuses a fourth one; digits
    // only count toward the length.
    let input = "HD~\
        RS*12*1.234*-12.34*12.~\
        RS*1234*-.123*12.34*-12.3~\
        RS*1*1.2345*1*.5~\
        RS*12345*12345*123.45*12345~\
        RS*1.5*1.2345*1.1234567890123456789*1.234~\
        RS*-*.*1e3*+1~\
        TR~";
    let diagnostics = parity(TYPED_SPEC, input);
    let found = kinds(&diagnostics);
    // The third RS: three short values and 1.2345, which scale 3 does not parse.
    assert!(found.contains(&("LengthOutOfRange", Some(1), None)));
    assert!(found.contains(&("TypeMismatch", Some(2), None)));
    // The fourth RS: four long values; the fifth: four type mismatches (too
    // many decimals).
    assert_eq!(
        found
            .iter()
            .filter(|(kind, ..)| *kind == "LengthOutOfRange")
            .count(),
        3 + 4,
        "{:#?}",
        rendered(&diagnostics)
    );
    assert_eq!(
        found
            .iter()
            .filter(|(kind, ..)| *kind == "TypeMismatch")
            .count(),
        1 + 4 + 4,
        "{:#?}",
        rendered(&diagnostics)
    );
}

#[test]
fn typed_composite_components_raise_the_same_diagnostics_read_or_unread() {
    let input = "HD~\
        CP*AB:12:1.2:20240229:1230:ab~\
        CP*ABC:1234:12.34:240229:123059:abcd~\
        CP*A:1:1:20230229:2460:a~\
        CP*ABCD:12345:12.345:2024022:12:abcde~\
        CP*:1.5:1.2345:X:X~\
        CP*AB:12:12:20240101:1200:ab:EXTRA~\
        CP*~\
        TR~";
    let diagnostics = parity(TYPED_SPEC, input);
    let found = kinds(&diagnostics);
    assert!(found.contains(&("RequiredElementMissing", Some(1), Some(1))));
    assert!(found.contains(&("CompositeShape", Some(1), Some(7))));
    for component in 1..=6 {
        assert!(
            found.contains(&("LengthOutOfRange", Some(1), Some(component)))
                || found.contains(&("TypeMismatch", Some(1), Some(component))),
            "component {component}: {:#?}",
            rendered(&diagnostics)
        );
    }
    assert!(found.len() >= 15, "{:#?}", rendered(&diagnostics));
}

#[test]
fn lengths_at_and_one_past_each_bound_raise_the_same_diagnostics_read_or_unread() {
    // AN and ID count bytes; DT is 6 or 8 by shape, TM 4 to 8.
    let input = "HD~\
        TX*ab*AB*240101*1230~\
        TX*abcd*ABCD*20240101*123045~\
        TX*ab*AB*240101*123~\
        TX*a*A*240101*1230~\
        TX*abcde*ABCDE*20240101*1230451~\
        TX***~\
        TR~";
    let diagnostics = parity(TYPED_SPEC, input);
    assert_eq!(
        kinds(&diagnostics),
        vec![
            // `123` is below TM's own minimum of four digits: a type error.
            ("TypeMismatch", Some(4), None),
            ("LengthOutOfRange", Some(1), None),
            ("LengthOutOfRange", Some(2), None),
            ("LengthOutOfRange", Some(1), None),
            ("LengthOutOfRange", Some(2), None),
            ("LengthOutOfRange", Some(4), None),
            ("RequiredElementMissing", Some(1), None),
        ],
        "{:#?}",
        rendered(&diagnostics)
    );
}

proptest! {
    #[test]
    fn typed_diagnostics_do_not_depend_on_what_columns_read(
        values in proptest::collection::vec(
            proptest::collection::vec(
                proptest::sample::select(b"0159-.:A".to_vec()),
                0..8,
            ),
            18,
        ),
        // 0 to 7 components: the spec defines 6, so 7 is a shape error.
        composite in proptest::collection::vec(
            proptest::collection::vec(
                proptest::sample::select(b"0159-.A".to_vec()),
                0..8,
            ),
            0..8,
        ),
    ) {
        let text: Vec<String> = values
            .iter()
            .map(|value| String::from_utf8(value.clone()).unwrap())
            .collect();
        let components: Vec<String> = composite
            .iter()
            .map(|value| String::from_utf8(value.clone()).unwrap())
            .collect();
        let input = format!(
            "HD~NA*{}~RS*{}~CP*{}~TX*{}~TR~",
            text[..10].join("*"),
            text[10..14].join("*"),
            components.join(":"),
            text[14..].join("*"),
        );
        let read_spec = Spec::from_json(TYPED_SPEC).unwrap();
        let (_, read) = project(&read_spec, &input);
        let (_, unread) = project(&without_tables(TYPED_SPEC), &input);
        prop_assert_eq!(unread, read);
    }
}

/// Code lists on a required element, an optional one, a time and a
/// component; each segment has a table that reads every element.
const CODED_SPEC: &str = r#"{"name":"coded",
    "loops":{"head":{"trigger":{"segment":"HD"},"occurrences":{"hd":{"segment":"HD","pos":0},"cd":{"segment":"CD","pos":1},"px":{"segment":"PX","pos":2}},"end":"TR"}},
    "segments":{
        "CD":{"elements":{
            "1":{"name":"qualifier","type":"ID","usage":"required","min":2,"max":3,"codes":["PE","PR"]},
            "2":{"name":"optional_code","type":"ID","min":1,"max":2,"codes":["A"]},
            "3":{"name":"stamp","type":"TM","min":4,"max":4,"codes":["0000","1200"]},
            "4":{"name":"free","type":"AN"}
        }},
        "PX":{"elements":{
            "1":{"name":"procedure","type":"AN","composite":{
                "1":{"name":"kind","type":"ID","usage":"required","codes":["AD","HC"]},
                "2":{"name":"code","type":"AN"}
            }}
        }}
    },
    "tables":{
        "cd":{"loops":["head"],"segment":"CD","columns":{
            "qualifier":{"element":1},"optional_code":{"element":2},
            "stamp":{"element":3},"free":{"element":4}
        }},
        "px":{"loops":["head"],"segment":"PX","columns":{
            "kind":{"element":1,"component":1},"code":{"element":1,"component":2}
        }}
    }
}"#;

#[test]
fn values_outside_their_code_list_raise_the_same_diagnostic_read_or_unread() {
    let input = "HD~\
        CD*PR*A*1200*anything~\
        CD*PE**0000~\
        CD*XX*B*0700~\
        PX*HC:99213~\
        PX*ZZ:99213~\
        PX*AD~\
        TR~";
    let diagnostics = parity(CODED_SPEC, input);
    assert_eq!(
        rendered(&diagnostics),
        vec![
            "SNIP 2 · element CD01 (qualifier) is not one of the 2 codes the spec lists for it (\"PE\", \"PR\") · segment #3, element 1 · at head#1 · datum \"XX\"",
            "SNIP 2 · element CD02 (optional_code) is not the one code the spec lists for it (\"A\") · segment #3, element 2 · at head#1 · datum \"B\"",
            "SNIP 2 · element CD03 (stamp) is not one of the 2 codes the spec lists for it (\"0000\", \"1200\") · segment #3, element 3 · at head#1 · datum \"0700\"",
            "SNIP 2 · element PX01-1 (kind) is not one of the 2 codes the spec lists for it (\"AD\", \"HC\") · segment #5, element 1, component 1 · at head#1 · datum \"ZZ\"",
        ]
    );
}

#[test]
fn a_value_that_fails_its_type_or_length_is_not_also_reported_against_its_codes() {
    // Empty optional values and empty composites raise nothing; an empty
    // required value is reported as missing, never as a code.
    let input = "HD~\
        CD*PRXX*ABC*120000~\
        CD*P*A*2599~\
        CD*~\
        PX*~\
        PX*:1~\
        TR~";
    let diagnostics = parity(CODED_SPEC, input);
    assert_eq!(
        kinds(&diagnostics),
        vec![
            ("LengthOutOfRange", Some(1), None),
            ("LengthOutOfRange", Some(2), None),
            ("LengthOutOfRange", Some(3), None),
            ("LengthOutOfRange", Some(1), None),
            ("TypeMismatch", Some(3), None),
            ("RequiredElementMissing", Some(1), None),
            ("RequiredElementMissing", Some(1), Some(1)),
        ],
        "{:#?}",
        rendered(&diagnostics)
    );
}

proptest! {
    #[test]
    fn code_diagnostics_do_not_depend_on_what_columns_read(
        values in proptest::collection::vec(
            proptest::collection::vec(
                proptest::sample::select(b"PERAHCD1207:".to_vec()),
                0..4,
            ),
            5,
        ),
    ) {
        let text: Vec<String> = values
            .iter()
            .map(|value| String::from_utf8(value.clone()).unwrap())
            .collect();
        let input = format!(
            "HD~CD*{}*{}*{}~PX*{}:{}~TR~",
            text[0], text[1], text[2], text[3], text[4],
        );
        let read_spec = Spec::from_json(CODED_SPEC).unwrap();
        let (_, read) = project(&read_spec, &input);
        let (_, unread) = project(&without_tables(CODED_SPEC), &input);
        prop_assert_eq!(unread, read);
    }
}

/// Two qualified `NM` occurrences with their own lists for `NM02`, and one
/// unqualified `DT` occurrence whose own list for `DT01` narrows the
/// element's. Each segment has a table that reads every element.
const OCCURRENCE_SPEC: &str = r#"{"name":"occurrence codes",
    "loops":{"head":{"trigger":{"segment":"HD"},"end":"TR","occurrences":{
        "hd":{"segment":"HD","pos":0},
        "patient":{"segment":"NM","pos":1,"qualifier":{"element":1,"codes":["QC"]},"elements":{"2":{"codes":["1"]}}},
        "insured":{"segment":"NM","pos":1,"qualifier":{"element":1,"codes":["IL"]},"elements":{"2":{"codes":["1","2"]},"3-1":{"codes":["A"]}}},
        "service_date":{"segment":"DT","pos":2,"elements":{"1":{"codes":["472"]}}}
    }}},
    "segments":{
        "NM":{"elements":{
            "1":{"name":"entity","type":"ID","codes":["IL","PR","QC"]},
            "2":{"name":"entity_type","type":"ID","codes":["1","2"]},
            "3":{"name":"id","type":"AN","composite":{
                "1":{"name":"kind","type":"ID","codes":["A","B"]},
                "2":{"name":"value","type":"AN"}
            }}
        }},
        "DT":{"elements":{
            "1":{"name":"qualifier","type":"ID","codes":["150","151","472"]},
            "2":{"name":"date","type":"DT"}
        }}
    },
    "tables":{
        "nm":{"loops":["head"],"segment":"NM","columns":{
            "entity":{"element":1},"entity_type":{"element":2},
            "kind":{"element":3,"component":1},"value":{"element":3,"component":2}
        }},
        "dt":{"loops":["head"],"segment":"DT","columns":{"qualifier":{"element":1},"date":{"element":2}}}
    }
}"#;

#[test]
fn an_occurrence_list_replaces_the_element_list_read_or_unread() {
    // `NM*QC*2` is valid for the element but not for `patient`; `NM*IL*2`
    // is valid for `insured`; `NM*PR` matches no occurrence and keeps the
    // element's lists; `DT*150` is valid for the element but not for the
    // loop's single `DT` occurrence, which has no qualifier.
    let input = "HD~\
        NM*QC*2*B:X~\
        NM*IL*2*B:X~\
        NM*PR*2*B:X~\
        DT*150*20240101~\
        DT*472*20240101~\
        TR~";
    let diagnostics = parity(OCCURRENCE_SPEC, input);
    assert_eq!(
        rendered(&diagnostics),
        vec![
            "SNIP 2 · element NM02 (entity_type) is not the one code the spec lists for it in occurrence \"patient\" (\"1\") · segment #1, element 2 · at head#1 · datum \"2\"",
            "SNIP 2 · element NM03-1 (kind) is not the one code the spec lists for it in occurrence \"insured\" (\"A\") · segment #2, element 3, component 1 · at head#1 · datum \"B\"",
            "SNIP 2 · element DT01 (qualifier) is not the one code the spec lists for it in occurrence \"service_date\" (\"472\") · segment #4, element 1 · at head#1 · datum \"150\"",
        ]
    );
}

#[test]
fn an_occurrence_entry_requires_and_shortens_its_element_there_only() {
    // `patient` requires NM03-2 and allows at most 2 characters there;
    // `insured` keeps the element's rule.
    let spec = OCCURRENCE_SPEC.replacen(
        r#""elements":{"2":{"codes":["1"]}}"#,
        r#""elements":{"2":{"codes":["1"]},"3-2":{"usage":"required","max":2}}"#,
        1,
    );
    let diagnostics = parity(&spec, "HD~NM*QC*1*A~NM*IL*1*A~NM*QC*1*A:XYZ~TR~");
    assert_eq!(
        rendered(&diagnostics),
        vec![
            "SNIP 2 · required element NM03-2 (value) is missing or empty in occurrence \"patient\" · segment #1, element 3, component 2 · at head#1 · datum \"\"",
            "SNIP 2 · element NM03-2 (value) has length 3; the spec allows at most 2 in occurrence \"patient\" · segment #3, element 3, component 2 · at head#1 · datum \"XYZ\"",
        ]
    );
}

proptest! {
    #[test]
    fn occurrence_code_diagnostics_do_not_depend_on_what_columns_read(
        values in proptest::collection::vec(
            proptest::collection::vec(
                proptest::sample::select(b"QCILPR12AB47:".to_vec()),
                0..4,
            ),
            5,
        ),
    ) {
        let text: Vec<String> = values
            .iter()
            .map(|value| String::from_utf8(value.clone()).unwrap())
            .collect();
        let input = format!(
            "HD~NM*{}*{}*{}~DT*{}*{}~TR~",
            text[0], text[1], text[2], text[3], text[4],
        );
        let read_spec = Spec::from_json(OCCURRENCE_SPEC).unwrap();
        let (_, read) = project(&read_spec, &input);
        let (_, unread) = project(&without_tables(OCCURRENCE_SPEC), &input);
        prop_assert_eq!(unread, read);
    }
}
