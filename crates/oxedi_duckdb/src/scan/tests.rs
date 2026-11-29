use std::path::PathBuf;
use std::sync::Arc;

use oxedi_core::api::{Builtin, ChosenSpec, Document, ReadOptions, Spec, SpecChoice, read};

use super::write::{cell_bytes, hugeint};
use super::{BoundSpec, project};
use crate::builtins::Builtins;
use crate::options::VersionOption;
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
                let alone = project(builtin.spec(), &document, table.name(), &name, None).unwrap();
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
    let Ok(named) = builtins.by_option(&VersionOption::Named("4010".to_owned())) else {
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
    let files = Builtin::packages()[..5]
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
        spec: BoundSpec::Given(stack.spec).choice(),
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
