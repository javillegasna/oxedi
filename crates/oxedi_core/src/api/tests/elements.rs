use crate::api::{DateMode, ELEMENTS_TABLE, Mask, SegmentChoice, elements_columns, elements_table};
use crate::column::Table;
use crate::document::Document;
use crate::spec::Spec;
use crate::value::ColumnType;

const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");
const ISA: &str = "ISA*00*          *00*          *ZZ*ACMEPAYER      *ZZ*SUNRISECLINIC  *240110*0900*^*00501*000000101*0*T*:~";

fn mask() -> Mask {
    Mask::new(b"a key of sixteen bytes or more", DateMode::Keep).unwrap()
}

fn table_of(bytes: &[u8], mask: Option<&Mask>) -> Table {
    let document = Document::parse(bytes).unwrap();
    elements_table(&Spec::builtin_835(), &document, SegmentChoice::Every, mask).unwrap()
}

/// The rows of segment `segment` as lines, NULL as `∅`, without the segment
/// column they all share.
fn lines(table: &Table, segment: usize) -> Vec<String> {
    let prefix = format!("{segment} | ");
    (0..table.len())
        .filter_map(|at| table.render_row(at))
        .filter_map(|line| line.strip_prefix(&prefix).map(str::to_owned))
        .collect()
}

#[test]
fn the_columns_are_nine_in_order_and_a_mask_drops_the_range_and_the_value() {
    let (text, count) = (ColumnType::Binary, ColumnType::Int64 { scale: 0 });
    let kinds = [count, text, count, count, count, count, count, text, text];
    let names = "segment kind element repetition component start end value name";
    let all = names.split(' ').map(str::to_owned).zip(kinds);
    assert_eq!(elements_columns(None), all.clone().collect::<Vec<_>>());
    let hidden = ["start", "end", "value"];
    let shown = all.filter(|(name, _)| !hidden.contains(&name.as_str()));
    assert_eq!(elements_columns(Some(&mask())), shown.collect::<Vec<_>>());
}

#[test]
fn a_segment_gives_its_id_then_its_elements_with_a_composite_before_its_components() {
    let table = table_of(SAMPLE, None);
    assert_eq!(table.name(), ELEMENTS_TABLE);
    assert_eq!(
        lines(&table, 24),
        [
            "id | ∅ | ∅ | ∅ | 725 | 728 | SVC | ∅",
            "composite | 1 | ∅ | ∅ | 729 | 737 | ∅ | composite_medical_procedure",
            "component | 1 | ∅ | 1 | 729 | 731 | HC | product_or_service_id_qualifier",
            "component | 1 | ∅ | 2 | 732 | 737 | 99213 | procedure_code",
            "simple | 2 | ∅ | ∅ | 738 | 741 | 200 | line_item_charge_amount",
            "simple | 3 | ∅ | ∅ | 742 | 745 | 150 | line_item_provider_payment_amount",
            "simple | 4 | ∅ | ∅ | 746 | 746 |  | national_uniform_billing_committee_revenue_code",
            "simple | 5 | ∅ | ∅ | 747 | 748 | 1 | units_of_service_paid_count",
        ]
    );
}

#[test]
fn the_header_keeps_its_repetition_byte_whole_and_splits_its_last_element_in_two_empty_values() {
    let header = lines(&table_of(SAMPLE, None), 0);
    assert_eq!(header.len(), 19);
    assert_eq!(header[0], "id | ∅ | ∅ | ∅ | 0 | 3 | ISA | ∅");
    assert_eq!(header[11], "simple | 11 | ∅ | ∅ | 82 | 83 | ^ | isa11");
    assert_eq!(
        header[16..],
        [
            "composite | 16 | ∅ | ∅ | 104 | 105 | ∅ | component_element_separator",
            "component | 16 | ∅ | 1 | 104 | 104 |  | ∅",
            "component | 16 | ∅ | 2 | 105 | 105 |  | ∅",
        ]
    );
}

#[test]
fn a_piece_without_text_gives_no_rows_and_an_unknown_place_has_no_name() {
    let input = format!("{ISA}~\nZZZ*1~N4*A*B*C*D*E*F*G*H~\n");
    let table = table_of(input.as_bytes(), None);
    assert!(lines(&table, 1).is_empty() && lines(&table, 4).is_empty());
    assert_eq!(
        lines(&table, 2),
        [
            "id | ∅ | ∅ | ∅ | 108 | 111 | ZZZ | ∅",
            "simple | 1 | ∅ | ∅ | 112 | 113 | 1 | ∅"
        ]
    );
    let n4 = lines(&table, 3);
    assert_eq!(
        n4[7],
        "simple | 7 | ∅ | ∅ | 129 | 130 | G | country_subdivision_code"
    );
    assert_eq!(n4[8], "simple | 8 | ∅ | ∅ | 131 | 132 | H | ∅");
}

#[test]
fn a_name_is_the_one_of_the_spec_the_file_is_read_with() {
    let input = format!("{ISA}N4*A*B*C*D*E*F*G~");
    let document = Document::parse(input.as_bytes()).unwrap();
    let table = elements_table(
        &Spec::builtin_835_4010(),
        &document,
        SegmentChoice::Every,
        None,
    )
    .unwrap();
    assert_eq!(
        lines(&table, 1)[7],
        "simple | 7 | ∅ | ∅ | 121 | 122 | G | ∅"
    );
}

#[test]
fn a_release_byte_keeps_the_range_as_written_and_the_value_without_it() {
    let input = format!("{ISA}REF*A?*B*C?:D:E~");
    let document = Document::parse_with_release(input.as_bytes(), Some(b'?')).unwrap();
    let table =
        elements_table(&Spec::builtin_835(), &document, SegmentChoice::Every, None).unwrap();
    assert_eq!(
        lines(&table, 1)[1..],
        [
            "simple | 1 | ∅ | ∅ | 110 | 114 | A*B | reference_identification_qualifier",
            "composite | 2 | ∅ | ∅ | 115 | 121 | ∅ | reference_identification",
            "component | 2 | ∅ | 1 | 115 | 119 | C:D | ∅",
            "component | 2 | ∅ | 2 | 120 | 121 | E | ∅",
        ]
    );
}

#[test]
fn a_masked_read_keeps_the_structure_and_the_names_only() {
    let masked = table_of(SAMPLE, Some(&mask()));
    assert_eq!(masked.len(), table_of(SAMPLE, None).len());
    assert_eq!(
        lines(&masked, 24)[..3],
        [
            "id | ∅ | ∅ | ∅ | ∅",
            "composite | 1 | ∅ | ∅ | composite_medical_procedure",
            "component | 1 | ∅ | 1 | product_or_service_id_qualifier",
        ]
    );
}
