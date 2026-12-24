use std::path::PathBuf;
use std::sync::Arc;

use oxedi_core::api::{
    Builtin, ChosenSpec, Diagnostic, Document, ReadOptions, Spec, SpecChoice, TableSource, read,
};

use super::BoundSpec;
use super::load::of_bound_transaction;
use super::write::{cell_bytes, hugeint};
use crate::builtins::Builtins;
use crate::error::ReadError;
use crate::options::{SetOption, VersionOption};
use crate::packages::stack_of;

#[test]
fn hugeint_splits_low_and_high_words() {
    for value in [0i128, 1, -1, 25_264_000, i128::MAX, i128::MIN] {
        let split = hugeint(value);
        let joined = (i128::from(split.upper) << 64) | i128::from(split.lower);
        assert_eq!(joined, value);
    }
}

#[test]
fn cell_bytes_reads_between_offsets() {
    let offsets = [0, 3, 3, 5];
    let bytes = b"abcde";
    assert_eq!(cell_bytes(&offsets, bytes, 0), Some(&b"abc"[..]));
    assert_eq!(cell_bytes(&offsets, bytes, 1), Some(&b""[..]));
    assert_eq!(cell_bytes(&offsets, bytes, 2), Some(&b"de"[..]));
    assert_eq!(cell_bytes(&offsets, bytes, 3), None);
}

#[test]
fn cell_bytes_refuses_offsets_past_the_data() {
    assert_eq!(cell_bytes(&[0, 9], b"abc", 0), None);
    assert_eq!(cell_bytes(&[-1, 2], b"abc", 0), None);
}

/// Every fixture and sample of the core that parses, with its name.
fn core_files() -> Vec<(String, Vec<u8>)> {
    let core = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../oxedi_core/tests");
    let mut files = Vec::new();
    for dir in ["fixtures", "samples"] {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(core.join(dir))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext != "md"))
            .collect();
        paths.sort();
        for path in paths {
            let bytes = std::fs::read(&path).unwrap();
            files.push((path.display().to_string(), bytes));
        }
    }
    files
}

#[test]
fn the_bound_table_alone_holds_the_rows_of_a_full_run_on_every_core_file() {
    let builtins = Builtins::load();
    let mut checked = 0;
    for (name, bytes) in core_files() {
        let Ok(document) = Document::parse(bytes.as_slice()) else {
            continue;
        };
        for builtin in builtins.iter() {
            let options = ReadOptions {
                spec: SpecChoice::Given(builtin.spec()),
                ..ReadOptions::default()
            };
            let Ok(reading) = read(bytes.as_slice(), options) else {
                panic!("{name} indexes");
            };
            for table in &reading.tables {
                let source = TableSource::Spec(table.name().to_owned());
                let alone = source.read(builtin.spec(), None, &document, None).unwrap();
                assert_eq!(
                    &alone,
                    table,
                    "{name}, {}: {}",
                    builtin.version().unwrap_or_default(),
                    table.name()
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 14 * 2 * 5, "{checked} tables compared");
}

#[test]
fn a_named_version_reads_a_file_with_its_spec_whatever_the_file_declares() {
    let declared = b"ISA*00*          *00*          *ZZ*SENDER         *ZZ*RECEIVER       *240101*1200*^*00501*000000001*0*P*:~\
        GS*HP*SENDER*RECEIVER*20240101*1200*1*X*005010X221A1~ST*835*0001~SE*2*0001~GE*1*1~IEA*1*000000001~";
    let Ok(document) = Document::parse(declared.to_vec()) else {
        panic!("the interchange indexes");
    };
    let builtins = Builtins::load();
    let Ok(named) = builtins.by_option(
        &SetOption::Fallback,
        &VersionOption::Named("4010".to_owned()),
    ) else {
        panic!("4010 is a built-in");
    };
    let given = SpecChoice::Given(named.spec()).choose(document.segments());
    assert!(matches!(given, ChosenSpec::Given(_)));
    assert!(std::ptr::eq(given.spec(), named.spec()));
    let from_file = SpecChoice::<&Spec>::Declared.choose(document.segments());
    let ChosenSpec::Builtin(builtin) = from_file else {
        panic!("a declared choice is a built-in");
    };
    assert_eq!(builtin.version.text(), "5010");
}

#[test]
fn a_given_stack_reads_a_file_as_its_builtin_does() {
    let files = Builtin::packages()[..6]
        .iter()
        .enumerate()
        .map(|(index, text)| (format!("p{index}.json"), text.as_bytes().to_vec()))
        .collect();
    let Ok(stack) = stack_of(files) else {
        panic!("the shipped 5010 stack loads");
    };
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../oxedi_core/tests/fixtures/balanced_5010_sample.txt");
    let bytes = std::fs::read(path).unwrap();
    let given = ReadOptions {
        spec: BoundSpec::Given(stack.spec, None).choice(),
        ..ReadOptions::default()
    };
    let declared = ReadOptions::<Arc<Spec>>::default();
    let (Ok(given), Ok(declared)) = (
        read(bytes.as_slice(), given),
        read(bytes.as_slice(), declared),
    ) else {
        panic!("the sample reads");
    };
    assert_eq!(given.tables, declared.tables);
}

#[test]
fn an_837_file_is_refused_under_the_default_set_and_read_under_its_own() {
    let professional = b"ISA*00*          *00*          *ZZ*SENDER         *ZZ*RECEIVER       *240101*1200*^*00501*000000001*0*P*:~\
        GS*HC*SENDER*RECEIVER*20240101*1200*1*X*005010X222A1~ST*837*0001*005010X222A1~SE*2*0001~GE*1*1~IEA*1*000000001~";
    let Ok(document) = Document::parse(professional.to_vec()) else {
        panic!("the interchange indexes");
    };
    let builtins = Builtins::load();
    let options = [
        VersionOption::FromFile,
        VersionOption::Named("5010".to_owned()),
        VersionOption::Named("4010".to_owned()),
    ];
    let bound_of = |set: &SetOption, option: &VersionOption| {
        let Ok(schema) = builtins.by_option(set, option) else {
            panic!("{set:?} {option:?} names a built-in");
        };
        option.bound_spec(schema)
    };
    for option in options {
        let bound = bound_of(&SetOption::Fallback, &option);
        let refused = bound_check(&bound, "a.837", &document);
        let Err(ReadError::OtherTransaction { source, .. }) = refused else {
            panic!("{option:?}: an 837 file is refused: {refused:?}");
        };
        assert_eq!(source.found, "837", "{option:?}");
    }
    let remittance = b"ISA*00*          *00*          *ZZ*SENDER         *ZZ*RECEIVER       *240101*1200*^*00501*000000001*0*P*:~\
        GS*HP*SENDER*RECEIVER*20240101*1200*1*X*005010X221A1~ST*835*0001~SE*2*0001~GE*1*1~IEA*1*000000001~";
    let Ok(other) = Document::parse(remittance.to_vec()) else {
        panic!("the interchange indexes");
    };
    let set = SetOption::Named("837".to_owned());
    for option in [
        VersionOption::FromFile,
        VersionOption::Named("5010".to_owned()),
    ] {
        let bound = bound_of(&set, &option);
        assert!(matches!(bound, BoundSpec::Declared { .. }) == (option == VersionOption::FromFile));
        assert!(
            bound_check(&bound, "a.837", &document).is_ok(),
            "{option:?}"
        );
        let refused = bound_check(&bound, "a.835", &other);
        let Err(ReadError::OtherTransaction { source, .. }) = refused else {
            panic!("{option:?}: an 835 file is refused: {refused:?}");
        };
        assert_eq!(source.found, "835", "{option:?}");
    }
}

#[test]
fn an_835_file_of_another_version_is_not_refused_as_another_transaction_set() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../oxedi_core/tests/fixtures/balanced_4010_sample.txt");
    let Ok(document) = Document::parse(std::fs::read(path).unwrap()) else {
        panic!("the sample indexes");
    };
    let bound = VersionOption::FromFile.bound_spec(Builtins::load().fallback());
    assert!(bound_check(&bound, "a.835", &document).is_ok());
}

#[test]
fn a_wrong_transaction_code_under_the_bound_version_is_read() {
    let typo = b"ISA*00*          *00*          *ZZ*SENDER         *ZZ*RECEIVER       *240101*1200*^*00501*000000001*0*P*:~\
        GS*HP*SENDER*RECEIVER*20240101*1200*1*X*005010X221A1~ST*853*0001~SE*2*0001~GE*1*1~IEA*1*000000001~";
    let Ok(document) = Document::parse(typo.to_vec()) else {
        panic!("the interchange indexes");
    };
    let bound = VersionOption::FromFile.bound_spec(Builtins::load().fallback());
    assert!(bound_check(&bound, "a.835", &document).is_ok());
}

/// The transaction check of `read_x12` bound with `bound`, over the built-in
/// the file chooses.
fn bound_check(bound: &BoundSpec, file: &str, document: &Document<'_>) -> Result<(), ReadError> {
    let chosen = bound.choice().choose(document.segments());
    of_bound_transaction(bound, chosen.builtin(), file, document)
}

#[test]
fn a_4010_file_with_a_wrong_transaction_code_is_read_when_no_version_is_named() {
    let typo = b"ISA*00*          *00*          *ZZ*SENDER         *ZZ*RECEIVER       *240101*1200*U*00401*000000001*0*P*:~\
        GS*HP*SENDER*RECEIVER*20240101*1200*1*X*004010X091A1~ST*853*0001~SE*2*0001~GE*1*1~IEA*1*000000001~";
    let Ok(document) = Document::parse(typo.to_vec()) else {
        panic!("the interchange indexes");
    };
    let builtins = Builtins::load();
    let from_file = VersionOption::FromFile.bound_spec(builtins.fallback());
    assert!(bound_check(&from_file, "a.835", &document).is_ok());
    let Ok(reading) = read(typo.as_slice(), ReadOptions::<Arc<Spec>>::default()) else {
        panic!("the interchange reads");
    };
    let at_st01 = |d: &Diagnostic| d.segment == Some(2) && d.element == Some(1);
    assert!(
        reading.diagnostics.iter().any(at_st01),
        "{:?}",
        reading.diagnostics
    );
    let Ok(five) = builtins.by_option(
        &SetOption::Fallback,
        &VersionOption::Named("5010".to_owned()),
    ) else {
        panic!("5010 is a built-in");
    };
    let named = VersionOption::Named("5010".to_owned()).bound_spec(five);
    assert!(bound_check(&named, "a.835", &document).is_err());
}
