//! Elements that may repeat: what is reported about them, and the rows of the
//! `elements` table, over one small spec.

use std::sync::Arc;

use oxedi_core::api::{
    Builtin, DelimiterChoice, Diagnostic, Document, Mask, ReadOptions, SegmentChoice, SnipLevel,
    Spec, SpecChoice, Table, TableSet, Tables, Validation, elements_table, read_with, validate,
};

const SAMPLE: &str = include_str!("repetitions/sample.txt");

/// The spec of `repetitions/package.json` over the shipped envelope.
fn spec() -> Arc<Spec> {
    match validate(
        include_str!("repetitions/package.json"),
        Builtin::packages(),
    ) {
        Validation::Yes(valid) => valid.loaded.spec,
        Validation::No(invalid) => panic!("{invalid}"),
    }
}

/// The sample with its header's delimiters and `body` as its transaction.
fn file(body: &str) -> String {
    let (head, rest) = SAMPLE.split_once("IK3*CLM~").unwrap();
    let (_, trailer) = rest.split_once("SE*").unwrap();
    format!("{head}{body}SE*{trailer}")
}

/// Every table of `text` and its diagnostics past level 1, which count the
/// segments the tests write.
fn read(text: &str) -> (Tables, Vec<Diagnostic>) {
    read_as(text, DelimiterChoice::FromHeader, None)
}

fn read_as(
    text: &str,
    delimiters: DelimiterChoice,
    mask: Option<&Mask>,
) -> (Tables, Vec<Diagnostic>) {
    let options = ReadOptions {
        spec: SpecChoice::Given(spec()),
        delimiters,
        mask,
    };
    let reading = read_with(text.as_bytes(), options, TableSet::All).unwrap();
    let ours = |found: &Diagnostic| found.level != SnipLevel::L1;
    let diagnostics = reading.diagnostics.into_iter().filter(ours).collect();
    (reading.tables, diagnostics)
}

/// The rows of `table`, each as its columns `names` rendered.
fn rows(table: &Table, names: &[&str]) -> Vec<String> {
    let cell = |name: &&str, row| table.column(name).unwrap().render(row).unwrap();
    (0..table.len())
        .map(|row| {
            let cells: Vec<String> = names.iter().map(|name| cell(name, row)).collect();
            cells.join(" | ")
        })
        .collect()
}

/// What is reported of the transaction `segment`.
fn reported(segment: &str) -> Vec<String> {
    let (_, found) = read(&file(&format!("IK3*CLM~{segment}~")));
    let found = found.iter().map(|found| found.rule.to_string());
    found.collect()
}

#[test]
fn each_repetition_is_checked_as_the_element() {
    let found = reported("CTX*A:TOO LONG A REF^:B*20240102^2024*N~DMG*A^Z~DMG*^");
    assert_eq!(
        found,
        [
            "element CTX01-2 (context_reference) has length 14; the spec allows 1 to 12",
            "required element CTX01-1 (context_name) is missing or empty",
            "element CTX02 (context_date) is not a valid DT (date CCYYMMDD or YYMMDD)",
            "element DMG01 (race_code) is not one of the 3 codes the spec lists for it (\"A\", \"B\", \"C\")",
            "required element DMG01 (race_code) is missing or empty",
        ]
    );
}

#[test]
fn more_repetitions_than_the_spec_allows_are_reported() {
    let (_, found) = read(&file("IK3*CLM~CTX**20240101^20240102^20240103^20240104~"));
    let [found] = found.as_slice() else {
        panic!("one diagnostic: {found:?}");
    };
    assert_eq!(
        found.rule.to_string(),
        "element CTX02 (context_date) repeats 4 times; the spec allows 3"
    );
    assert_eq!((found.element, found.component), (Some(2), None));
    assert_eq!(found.datum, b"20240104");
}

#[test]
fn the_elements_table_numbers_each_repetition_with_its_bytes() {
    let document = Document::parse(SAMPLE.as_bytes()).unwrap();
    let table = elements_table(&spec(), &document, SegmentChoice::Every, None).unwrap();
    let names = [
        "segment",
        "kind",
        "element",
        "repetition",
        "component",
        "value",
    ];
    let shown = rows(&table, &names);
    let of = |segment: &str| -> Vec<&str> {
        let own = shown.iter().filter_map(|row| row.strip_prefix(segment));
        own.collect()
    };
    assert_eq!(
        of("4 | "),
        [
            "id | ∅ | ∅ | ∅ | CTX",
            "composite | 1 | 1 | ∅ | ∅",
            "component | 1 | 1 | 1 | TESTCLAIM01",
            "component | 1 | 1 | 2 | SVC02",
            "simple | 1 | 2 | ∅ | TESTLINE02",
            "simple | 2 | 1 | ∅ | 20240102",
            "simple | 2 | 2 | ∅ | 20240103",
            "simple | 3 | ∅ | ∅ | A^B",
            "composite | 4 | ∅ | ∅ | ∅",
            "component | 4 | ∅ | 1 | CLM",
            "component | 4 | ∅ | 2 | 5",
        ]
    );
    let texts = rows(&table, &["start", "end", "value"]);
    for text in texts.iter().filter(|text| !text.ends_with('∅')) {
        let mut parts = text.splitn(3, " | ");
        let mut at = || parts.next().unwrap();
        let (start, end): (usize, usize) = (at().parse().unwrap(), at().parse().unwrap());
        assert_eq!(&SAMPLE[start..end], at());
    }
}
