//! Elements that may repeat: the lists a read gives, what is reported about
//! them, and the rows of the `elements` table, over one small spec.

use std::sync::Arc;

use oxedi_core::api::{
    Builtin, Cell, ColumnData, ColumnType, DateMode, DelimiterChoice, Delimiters, Diagnostic,
    Document, Envelope, ListCell, Mask, ReadOptions, SegmentChoice, SnipLevel, Spec, SpecChoice,
    Table, TableSet, Tables, Validation, elements_table, read_with, validate, write_with_findings,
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

/// The rows of the `errors` table: its contexts, dates and note.
fn errors(tables: &Tables) -> Vec<String> {
    rows(
        tables.get("errors").unwrap(),
        &["contexts", "dates", "note"],
    )
}

/// The one row the transaction `segment` gives, and what is reported.
fn row_of(segment: &str) -> (String, Vec<String>) {
    let (tables, found) = read(&file(&format!("IK3*CLM~{segment}~")));
    let found = found.iter().map(|found| found.rule.to_string());
    (errors(&tables).remove(0), found.collect())
}

#[test]
fn a_repeating_element_reads_as_the_list_of_its_repetitions() {
    let (tables, found) = read(SAMPLE);
    assert_eq!(found, []);
    assert_eq!(
        errors(&tables),
        [
            "[{ctx01_01: TESTCLAIM01, ctx01_02: SVC02}, {ctx01_01: TESTLINE02, ctx01_02: ∅}] | [2024-01-02, 2024-01-03] | A^B",
            "[{ctx01_01: TESTCLAIM02, ctx01_02: ∅}] | ∅ | ∅",
            "∅ | ∅ | ∅",
            "[{ctx01_01: A, ctx01_02: ∅}, {ctx01_01: , ctx01_02: ∅}, {ctx01_01: B, ctx01_02: C}] | [2024-01-04, ∅] | ∅",
        ]
    );
}

#[test]
fn the_automatic_tables_have_one_list_column_per_repeating_element() {
    let (tables, _) = read(SAMPLE);
    let claims = tables.get("2100").unwrap();
    let kind = |name| claims.column(name).unwrap().kind().to_string();
    assert_eq!(
        kind("context_ctx01"),
        "list<struct<ctx01_01: binary, ctx01_02: binary>>"
    );
    assert_eq!(kind("context_ctx02"), "list<date32>");
    assert_eq!(kind("context_ctx04_01"), "binary");
    assert!(claims.column("context_ctx01_01").is_none());
    let codes = tables.get("2100_demographics").unwrap();
    assert_eq!(rows(codes, &["dmg01"]), ["[A, B]", "[C]"]);
}

#[test]
fn an_element_that_is_there_but_empty_is_null() {
    assert_eq!(row_of("CTX****CLM:5").0, "∅ | ∅ | ");
    assert_eq!(
        row_of("CTX*^").0,
        "[{ctx01_01: , ctx01_02: ∅}, {ctx01_01: , ctx01_02: ∅}] | ∅ | ∅"
    );
}

#[test]
fn each_repetition_is_checked_as_the_element() {
    let (row, found) = row_of("CTX*A:TOO LONG A REF^:B*20240102^2024*N~DMG*A^Z~DMG*^");
    assert_eq!(
        row,
        "[{ctx01_01: A, ctx01_02: TOO LONG A REF}, {ctx01_01: , ctx01_02: B}] | [2024-01-02, ∅] | N"
    );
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
fn more_repetitions_than_the_spec_allows_are_kept_and_reported() {
    let (tables, found) = read(&file("IK3*CLM~CTX**20240101^20240102^20240103^20240104~"));
    assert_eq!(
        errors(&tables),
        ["∅ | [2024-01-01, 2024-01-02, 2024-01-03, 2024-01-04] | ∅"]
    );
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
fn a_separator_in_an_element_that_may_not_repeat_is_text() {
    let (row, found) = row_of("CTX***A^B*CLM:5^NM1:6");
    assert_eq!(row, "∅ | ∅ | A^B");
    assert_eq!(
        found,
        [
            "element CTX04 (place) has 3 components; the spec declares 2",
            "element CTX04-2 (place_element) is not a valid N0 (integer with 0 implied decimals)",
        ]
    );
}

#[test]
fn a_file_with_no_repetition_separator_has_lists_of_one() {
    let old = SAMPLE.replace("*^*00501*", "*U*00401*");
    let (tables, _) = read(&old);
    assert_eq!(
        errors(&tables)[0],
        "[{ctx01_01: TESTCLAIM01, ctx01_02: SVC02^TESTLINE02}] | [∅] | A^B"
    );
}

#[test]
fn a_released_separator_does_not_split() {
    let text = file("IK3*CLM~CTX*A?^B:C?:D^E~");
    let header = Delimiters::from_isa(text.as_bytes()).unwrap();
    let released = header.with_release(b'?');
    let (tables, _) = read_as(&text, DelimiterChoice::Given(released), None);
    assert_eq!(
        errors(&tables),
        ["[{ctx01_01: A^B, ctx01_02: C:D}, {ctx01_01: E, ctx01_02: ∅}] | ∅ | ∅"]
    );
}

#[test]
fn a_mask_hides_a_marked_list_whole_and_shows_a_clear_one() {
    let mask = Mask::new(b"a key of sixteen bytes or more", DateMode::Keep).unwrap();
    let (tables, _) = read_as(SAMPLE, DelimiterChoice::FromHeader, Some(&mask));
    assert_eq!(errors(&tables)[0], "∅ | [2024-01-02, 2024-01-03] | A^B");
    // An automatic column is masked until something says what it holds.
    let claims = tables.get("2100").unwrap();
    assert_eq!(claims.column("context_ctx01").unwrap().null_count(), 4);
    assert_eq!(claims.column("context_ctx02").unwrap().null_count(), 4);
    let (_, found) = read_as(
        &file("IK3*CLM~CTX*A^B^C^SECRET:X~"),
        DelimiterChoice::FromHeader,
        Some(&mask),
    );
    assert!(!found[0].to_string().contains("SECRET"), "{}", found[0]);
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

/// The automatic tables of `text`: the declared one cannot be written with them.
fn automatic(text: &str) -> Tables {
    let (tables, _) = read(text);
    let automatic = (tables.iter()).filter(|table| table.name() != "errors");
    Tables::new(automatic.cloned().collect())
}

/// Writes the automatic tables of `text` with the delimiters it was read with, and
/// the rendered findings.
fn written(text: &str) -> (String, Vec<String>) {
    write_tables(text, &automatic(text))
}

fn write_tables(text: &str, tables: &Tables) -> (String, Vec<String>) {
    let mut envelope = Envelope::new("ZZ", "TESTSENDER", "ZZ", "TESTRECEIVER", 19_723, 43_200);
    envelope.delimiters = Delimiters::from_isa(text.as_bytes()).unwrap();
    let (bytes, findings) = write_with_findings(&spec(), tables, &envelope).unwrap();
    let findings = findings.iter().map(|found| found.to_string()).collect();
    (String::from_utf8(bytes).unwrap(), findings)
}

#[test]
fn the_lists_write_back_to_the_segments_they_were_read_from() {
    // The repetition separator in a value is a finding, as before.
    let source = SAMPLE.replace("A^B*CLM", "N*CLM");
    let (text, findings) = written(&source);
    assert_eq!(findings, Vec::<String>::new());
    let body = |text: &str| {
        text.replace('\n', "")
            .split_once("~ST*")
            .unwrap()
            .1
            .to_owned()
    };
    assert_eq!(body(&text), body(&source));
    let lists = ["2100", "2100_demographics"];
    for name in lists {
        let (before, after) = (automatic(&source), automatic(&text));
        assert_eq!(before.get(name), after.get(name));
    }
}

#[test]
fn a_repetition_that_holds_the_separator_is_a_finding() {
    let source = SAMPLE.replace("A^B*CLM", "N*CLM");
    let mut tables: Vec<Table> = automatic(&source).iter().cloned().collect();
    let codes = tables
        .iter_mut()
        .find(|table| table.name() == "2100_demographics");
    let codes = codes.unwrap();
    let mut items = ColumnData::new(ColumnType::Binary);
    items.push(Cell::Binary(b"A^")).unwrap();
    let row = [1, 8, 1, 1, 1, 3].map(Cell::Int64);
    codes.take_rows();
    codes
        .push_row(&[&row[..], &[Cell::List(ListCell::of(&items))]].concat())
        .unwrap();
    let (_, findings) = write_tables(&source, &Tables::new(tables));
    assert_eq!(
        findings,
        [
            "table \"2100_demographics\" row index 0 column \"dmg01\" writes DMG01 with \"A^\", which holds the repetition separator \"^\"; a value cannot hold the interchange's delimiters"
        ]
    );
}
