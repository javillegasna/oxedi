//! The tables read alone: a name and a choice of segments turned into a
//! value, what each value refuses and the rows it reads.

use crate::api::{
    SegmentChoice, TableSource, elements_columns, elements_table, file_columns, file_table, read,
    segments_columns, segments_table,
};
use crate::column::{NestedType, RowError};
use crate::document::Document;
use crate::process::TableReadError;
use crate::spec::{NamedTablesError, Spec, TableSet, TableSourceError, UnknownTable, WholeRead};
use crate::spec_load::{Builtin, Version};

const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/balanced_5010_sample.txt");
const RANGE: SegmentChoice = SegmentChoice::Range {
    first: 24,
    count: 1,
};

#[test]
fn a_name_is_its_table_and_only_the_tables_with_a_row_per_segment_keep_a_range() {
    for chosen in [SegmentChoice::Every, RANGE] {
        let of = |name| TableSource::of(name, chosen);
        assert_eq!(of("segments"), Ok(TableSource::Segments(chosen)));
        assert_eq!(of("elements"), Ok(TableSource::Elements(chosen)));
    }
    let of = |name| TableSource::of(name, SegmentChoice::Every);
    assert_eq!(of("file"), Ok(TableSource::File));
    assert_eq!(of("claims"), Ok(TableSource::Spec("claims".to_owned())));
    assert_eq!(of("diagnostics"), Err(WholeRead::Diagnostics.into()));
    assert_eq!(of("*"), Err(WholeRead::Every.into()));
    for name in ["file", "claims", "diagnostics", "*"] {
        let table = name.to_owned();
        let refused = TableSourceError::NoRowPerSegment { table };
        assert_eq!(TableSource::of(name, RANGE), Err(refused), "{name}");
    }
}

#[test]
fn only_a_table_of_the_spec_checks_the_transaction() {
    for (name, checks) in [
        ("claims", true),
        ("file", false),
        ("segments", false),
        ("elements", false),
    ] {
        let source = TableSource::of(name, SegmentChoice::Every).unwrap();
        assert_eq!(source.checks_transaction(), checks, "{name}");
    }
}

#[test]
fn a_range_for_a_table_with_no_row_per_segment_says_which_tables_take_one() {
    let error = TableSource::of("claims", RANGE).unwrap_err();
    assert_eq!(
        error.to_string(),
        "a range of segments was given for table \"claims\", which has no row per segment; \
         give a range only for table \"segments\" or \"elements\""
    );
}

#[test]
fn a_name_only_a_whole_read_gives_says_what_it_stands_for() {
    let text = |name| TableSourceError::from(name).to_string();
    assert_eq!(
        text(WholeRead::Diagnostics),
        "table \"diagnostics\" is not read alone: the name stands for the diagnostics of a \
         read, which a read of the whole file gives; read the whole file"
    );
    assert_eq!(
        text(WholeRead::Every),
        "table \"*\" is not read alone: the name stands for every table at once, which a read \
         of the whole file gives; read the whole file"
    );
}

#[test]
fn each_source_reads_the_rows_and_names_the_columns_of_its_own_function() {
    let builtin = Builtin::find("835", Version::V5010).unwrap();
    let (spec, mask) = (builtin.spec.as_ref(), None);
    let document = Document::parse(SAMPLE).unwrap();
    let read = |source: TableSource| source.read(spec, Some(builtin), &document, mask);
    let columns = |source: TableSource| {
        let columns = source.columns(spec, mask).unwrap().into_iter();
        let scalar = |(name, kind): (String, NestedType)| (name, kind.scalar().unwrap());
        columns.map(scalar).collect::<Vec<_>>()
    };
    let file = file_table(Some(builtin), &document).unwrap();
    assert_eq!(read(TableSource::File), Ok(file));
    assert_eq!(columns(TableSource::File), file_columns());
    let segments = segments_table(spec, &document, RANGE, mask).unwrap();
    assert_eq!(read(TableSource::Segments(RANGE)), Ok(segments));
    assert_eq!(
        columns(TableSource::Segments(RANGE)),
        segments_columns(mask)
    );
    let elements = elements_table(spec, &document, RANGE, mask).unwrap();
    assert_eq!(read(TableSource::Elements(RANGE)), Ok(elements));
    assert_eq!(
        columns(TableSource::Elements(RANGE)),
        elements_columns(mask)
    );
}

#[test]
fn a_table_of_the_spec_read_alone_holds_the_rows_of_a_whole_read() {
    let spec = Spec::builtin_835();
    let document = Document::parse(SAMPLE).unwrap();
    let whole = read::<&Spec>(SAMPLE, Default::default()).unwrap();
    for table in &whole.tables {
        let source = TableSource::Spec(table.name().to_owned());
        let alone = source.read(&spec, None, &document, None).unwrap();
        assert_eq!(&alone, table, "{}", table.name());
        let kinds = table
            .columns()
            .iter()
            .map(|(name, data)| (name.clone(), data.kind()));
        assert_eq!(
            source.columns(&spec, None).unwrap(),
            kinds.collect::<Vec<_>>()
        );
    }
    let automatic = (spec.tables_of(TableSet::All).unwrap().iter())
        .find(|table| spec.table(&table.name).is_none())
        .unwrap();
    let source = TableSource::Spec(automatic.name.clone());
    let alone = source.read(&spec, None, &document, None).unwrap();
    assert_eq!(alone.name(), automatic.name);
}

#[test]
fn a_name_the_spec_has_no_table_for_is_refused_with_the_tables_there_are() {
    let spec = Spec::builtin_835();
    let document = Document::parse(SAMPLE).unwrap();
    let source = TableSource::Spec("claimz".to_owned());
    let declared = source.columns(&spec, None).unwrap_err();
    assert_eq!(declared, spec.require_table("claimz").unwrap_err());
    let error = source.read(&spec, None, &document, None).unwrap_err();
    let TableReadError::Named(NamedTablesError::Unknown(unknown)) = &error else {
        panic!("{error:?}");
    };
    assert_eq!(error.to_string(), unknown.to_string());
    assert!(
        error
            .to_string()
            .starts_with("table \"claimz\" is not a table of the spec; its tables are ")
    );
}

#[test]
fn a_table_read_error_writes_its_inner_text_in_full() {
    let unknown = UnknownTable {
        name: "claimz".to_owned(),
        tables: vec!["claims".to_owned()],
    };
    assert_eq!(
        TableReadError::from(NamedTablesError::Unknown(unknown)).to_string(),
        "table \"claimz\" is not a table of the spec; its tables are \"claims\""
    );
    let row = RowError::Arity {
        table: "file".to_owned(),
        expected: 8,
        found: 7,
    };
    assert_eq!(
        TableReadError::from(row.clone()).to_string(),
        row.to_string()
    );
}
