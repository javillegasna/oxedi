//! The syntax rules a write plan refuses: those the written columns and codes
//! break whatever the rows hold.

use serde_json::json;

use crate::spec::Spec;
use crate::write::{Refusal, WritePlan};

/// A spec whose loop `L` holds occurrence `x` of `AA`, qualified by the single
/// code `Q` in `AA01`, with `syntax` on `AA` and `AA08` required with the single
/// code `Z`; table `t` writes one column per element of `elements`. Occurrence `y` of `BB` repeats a group of three from
/// `BB02`, which table `r` writes, under rules that only its later groups keep.
fn spec(syntax: &[&str], elements: &[usize]) -> Spec {
    let defs: serde_json::Map<String, serde_json::Value> = (1..=8)
        .map(|n| {
            (
                n.to_string(),
                json!({"name": format!("e{n}"), "type": "AN"}),
            )
        })
        .collect();
    let mut coded = defs.clone();
    coded.insert(
        "8".into(),
        json!({"name": "e8", "type": "AN", "usage": "required", "codes": ["Z"]}),
    );
    let columns: serde_json::Map<String, serde_json::Value> = elements
        .iter()
        .map(|n| (format!("c{n}"), json!({"occurrence": "x", "element": n})))
        .collect();
    let text = json!({"name": "w",
        "loops": {"L": {"trigger": {"segment": "AA", "where": {"1": "Q"}}, "occurrences": {
            "x": {"segment": "AA", "pos": 10, "qualifier": {"element": 1, "codes": ["Q"]}},
            "y": {"segment": "BB", "pos": 20}}}},
        "segments": {"AA": {"elements": coded, "syntax": syntax},
            "BB": {"elements": defs, "syntax": ["R0508", "C0205"]}},
        "tables": {"t": {"loops": ["L"], "columns": columns},
            "r": {"loops": ["L"], "segment": "BB", "repeat": {"from": 2, "step": 3}, "columns": {
                "g0": {"group_element": 0}, "g1": {"group_element": 1},
                "g2": {"group_element": 2}}}}})
    .to_string();
    Spec::from_json(&text).unwrap()
}

/// The refusals of the write plan of `spec`.
fn refusals(spec: &Spec) -> Vec<Refusal> {
    WritePlan::new(spec)
        .err()
        .map_or_else(Vec::new, |error| error.refusals)
}

#[test]
fn a_column_whose_pair_partner_has_no_source_is_refused() {
    let refused = refusals(&spec(&["P0304"], &[3]));
    let [refusal] = refused.as_slice() else {
        panic!("{refused:?}");
    };
    assert_eq!(
        refusal.to_string(),
        "syntax rule P0304 of AA cannot hold in occurrence \"x\" of loop \"L\", which table \
         \"t\" writes: AA04 has no column and no code to write"
    );
    assert_eq!(
        refusal.remedy(),
        "add a column for AA04, or remove the column or code that writes its partner"
    );
}

#[test]
fn a_code_counts_as_a_source() {
    assert_eq!(refusals(&spec(&["P0103"], &[3])), []);
}

#[test]
fn an_exclusion_is_never_refused() {
    assert_eq!(refusals(&spec(&["E0304"], &[3, 4])), []);
}

#[test]
fn a_conditional_whose_condition_is_not_written_is_not_refused() {
    assert_eq!(refusals(&spec(&["C0403"], &[3])), []);
}

#[test]
fn a_required_rule_with_no_written_position_is_refused() {
    let refused = refusals(&spec(&["R0203"], &[4]));
    let [refusal] = refused.as_slice() else {
        panic!("{refused:?}");
    };
    assert_eq!(
        refusal.to_string(),
        "syntax rule R0203 of AA cannot hold in occurrence \"x\" of loop \"L\", which table \
         \"t\" writes: none of AA02 and AA03 has a column or a code to write"
    );
    assert_eq!(refusal.remedy(), "add a column for one of AA02 and AA03");
}

#[test]
fn a_repeat_writes_its_group_in_every_group() {
    assert_eq!(refusals(&spec(&[], &[3])), []);
}

#[test]
fn a_list_conditional_wants_one_of_its_others() {
    let refused = refusals(&spec(&["L040506"], &[4]));
    let [refusal] = refused.as_slice() else {
        panic!("{refused:?}");
    };
    assert_eq!(
        refusal.to_string(),
        "syntax rule L040506 of AA cannot hold in occurrence \"x\" of loop \"L\", which table \
         \"t\" writes: none of AA05 and AA06 has a column or a code to write"
    );
    assert_eq!(
        refusal.remedy(),
        "add a column for one of AA05 and AA06, or remove the column or code that writes AA04"
    );
}

#[test]
fn a_partner_a_code_writes_is_named_as_a_column_or_code() {
    let refused = refusals(&spec(&["P0408"], &[3]));
    let [refusal] = refused.as_slice() else {
        panic!("{refused:?}");
    };
    assert_eq!(
        refusal.remedy(),
        "add a column for AA04, or remove the column or code that writes its partner"
    );
}

#[test]
fn an_exclusion_two_codes_break_is_left_to_the_rows() {
    assert_eq!(refusals(&spec(&["E0108"], &[3])), []);
}
