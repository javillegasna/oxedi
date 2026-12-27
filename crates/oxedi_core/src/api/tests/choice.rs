use std::sync::Arc;

use crate::api::{
    ChosenSpec, DateMode, DelimiterChoice, Mask, SegmentChoice, SpecChoice, elements_table,
    segments_table,
};
use crate::column::Table;
use crate::delimiters::Delimiters;
use crate::document::{Document, DocumentError};
use crate::segment::Segment;
use crate::spec::Spec;
use crate::spec_load::{Builtin, Version};

const FOUR_TEN: &[u8] = include_bytes!("../../../tests/fixtures/balanced_4010_sample.txt");

#[test]
fn declared_chooses_the_builtin_the_file_declares() {
    let document = Document::parse(FOUR_TEN).unwrap();
    let chosen = SpecChoice::<Arc<Spec>>::Declared.choose(document.segments());
    assert!(matches!(
        chosen,
        ChosenSpec::Builtin(b)
            if std::ptr::eq(b, Builtin::select(document.segments())) && b.version == Version::V4010
    ));
}

#[test]
fn only_a_chosen_builtin_is_a_builtin() {
    let document = Document::parse(FOUR_TEN).unwrap();
    let declared = SpecChoice::<Arc<Spec>>::Declared.choose(document.segments());
    let builtin = declared.builtin().map(|builtin| builtin.version);
    assert_eq!(builtin, Some(Version::V4010));
    let given = SpecChoice::Given(Arc::new(Spec::builtin_835())).choose(document.segments());
    assert!(given.builtin().is_none());
}

#[test]
fn given_reads_no_segment() {
    let never = std::iter::from_fn(|| -> Option<Segment<'static>> { panic!("read a segment") });
    let chosen = SpecChoice::Given(Arc::new(Spec::builtin_835())).choose(never);
    assert!(matches!(chosen, ChosenSpec::Given(_)));
}

#[test]
fn the_defaults_are_declared_and_from_header() {
    assert!(matches!(
        SpecChoice::<Arc<Spec>>::default(),
        SpecChoice::Declared
    ));
    assert_eq!(DelimiterChoice::default(), DelimiterChoice::FromHeader);
}

#[test]
fn given_delimiters_read_a_file_without_an_isa() {
    let bytes = b"ST*835*1~SE*2*1~".as_slice();
    let given = DelimiterChoice::Given(Delimiters::new(b'*', b':', b'~'));
    assert_eq!(given.document(bytes).unwrap().len(), 2);
    assert!(matches!(
        DelimiterChoice::FromHeader.document(bytes),
        Err(DocumentError::Isa(_))
    ));
    assert!(DelimiterChoice::FromHeader.tokenizer(b"ST*835*1~").is_err());
}

/// The segments of the fixture, the last a line break alone.
const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");

/// Ranges inside the fixture's 63 segments, across its end, past it, of no
/// segment and too large to add up.
const RANGES: [(usize, usize); 8] = [
    (0, 1),
    (24, 1),
    (17, 10),
    (60, 50),
    (63, 1),
    (5, 0),
    (62, usize::MAX),
    (usize::MAX, usize::MAX),
];

#[test]
fn a_range_chooses_its_segments_up_to_the_last_and_none_past_it() {
    let indexes = |first, count| SegmentChoice::Range { first, count }.indexes(63);
    let chosen = RANGES.map(|(first, count)| indexes(first, count));
    let expected = [0..1, 24..25, 17..27, 60..63, 0..0, 0..0, 62..63, 0..0];
    assert_eq!(chosen, expected);
    assert_eq!(SegmentChoice::default().indexes(63), 0..63);
    assert_eq!(SegmentChoice::Every.indexes(0), 0..0);
}

/// The rows of `table` as lines, those of the segments `chosen` holds: the
/// segment's index is every row's first cell.
fn lines_of(table: &Table, chosen: &std::ops::Range<usize>) -> Vec<String> {
    (0..table.len())
        .filter_map(|at| table.render_row(at))
        .filter(|line| {
            let segment = line.split(" | ").next().and_then(|cell| cell.parse().ok());
            segment.is_some_and(|segment: usize| chosen.contains(&segment))
        })
        .collect()
}

#[test]
fn a_range_gives_the_rows_every_segment_gives_for_its_segments_masked_or_not() {
    type Build = fn(&Spec, &Document<'_>, SegmentChoice, Option<&Mask>) -> Table;
    let builds: [Build; 2] = [
        |spec, document, segments, mask| segments_table(spec, document, segments, mask).unwrap(),
        |spec, document, segments, mask| elements_table(spec, document, segments, mask).unwrap(),
    ];
    let spec = Spec::builtin_835();
    let document = Document::parse(SAMPLE).unwrap();
    let key = Mask::new(b"a key of sixteen bytes or more", DateMode::Keep).unwrap();
    for (build, mask) in [
        (builds[0], None),
        (builds[1], None),
        (builds[0], Some(&key)),
        (builds[1], Some(&key)),
    ] {
        let every = build(&spec, &document, SegmentChoice::Every, mask);
        for (first, count) in RANGES {
            let range = SegmentChoice::Range { first, count };
            let table = build(&spec, &document, range, mask);
            let chosen = range.indexes(document.len());
            assert_eq!(
                lines_of(&table, &(0..usize::MAX)),
                lines_of(&every, &chosen),
                "{range:?}"
            );
            assert_eq!(table.len(), lines_of(&every, &chosen).len(), "{range:?}");
        }
    }
}

#[test]
fn one_segment_of_the_elements_table_is_its_identifier_and_its_elements() {
    let document = Document::parse(SAMPLE).unwrap();
    let one = SegmentChoice::Range {
        first: 17,
        count: 1,
    };
    let table = elements_table(&Spec::builtin_835(), &document, one, None).unwrap();
    assert_eq!(
        table.render_row(0).unwrap(),
        "17 | id | ∅ | ∅ | ∅ | 550 | 553 | CLP | ∅"
    );
    assert!(lines_of(&table, &(17..18)).len() == table.len() && table.len() > 1);
}
