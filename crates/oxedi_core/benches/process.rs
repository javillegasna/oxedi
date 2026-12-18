//! Throughput of the whole processor (engine, checker, projector) over the
//! three largest samples in bytes, in table rows and under a mask, and of the two tables
//! about the file itself (`segments`, `elements`) in bytes: of every segment,
//! and of the last two alone, the range that costs `segments` the most.

mod common;

use common::{SAMPLES, load_from};
use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use oxedi_core::api::{SegmentChoice, elements_table, segments_table};
use oxedi_core::mask::Mask;
use oxedi_core::vocabulary::DateMode;
use oxedi_core::{document::Document, process::Processor, spec::Spec};
use std::hint::black_box;

/// Indexes the bytes, runs the processor over the document and returns how
/// many table rows it produced.
fn run_process(spec: &Spec, bytes: &[u8], mask: Option<&Mask>) -> usize {
    let document = Document::parse(bytes).expect("sample has an ISA");
    let (tables, _) = Processor::run(spec, &document, mask);
    tables.iter().map(|table| table.len()).sum()
}

/// The processor's throughput in bytes over each sample, under `mask`.
fn bytes_group(c: &mut Criterion, group: &str, mask: Option<&Mask>) {
    let spec = Spec::builtin_835();
    let mut group = c.benchmark_group(group);
    for name in SAMPLES {
        let bytes = load_from("tests/samples", name);
        group.throughput(Throughput::Bytes(bytes.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(name), &bytes, |b, bytes| {
            b.iter(|| run_process(&spec, black_box(bytes), mask));
        });
    }
    group.finish();
}

fn process_samples(c: &mut Criterion) {
    bytes_group(c, "process", None);
}

fn process_rows_samples(c: &mut Criterion) {
    let spec = Spec::builtin_835();
    let mut group = c.benchmark_group("process_rows");
    for name in SAMPLES {
        let bytes = load_from("tests/samples", name);
        let rows = run_process(&spec, &bytes, None);
        group.throughput(Throughput::Elements(rows as u64));
        group.bench_with_input(BenchmarkId::from_parameter(name), &bytes, |b, bytes| {
            b.iter(|| run_process(&spec, black_box(bytes), None));
        });
    }
    group.finish();
}

fn process_masked_samples(c: &mut Criterion) {
    let mask = Mask::new(b"oxedi-bench-key-0", DateMode::Shift).expect("a 16-byte key");
    bytes_group(c, "process_masked", Some(&mask));
}

fn file_tables_samples(c: &mut Criterion) {
    let spec = Spec::builtin_835();
    let mut group = c.benchmark_group("file_tables");
    for name in SAMPLES {
        let bytes = load_from("tests/samples", name);
        let document = Document::parse(&bytes).expect("sample has an ISA");
        group.throughput(Throughput::Bytes(bytes.len() as u64));
        // Two pieces, since the last may be a line break alone, with no text.
        let end = SegmentChoice::Range {
            first: document.len().saturating_sub(2),
            count: 2,
        };
        for (which, segments) in [("", SegmentChoice::Every), ("_at_end", end)] {
            group.bench_function(BenchmarkId::new(format!("segments{which}"), name), |b| {
                b.iter(|| {
                    segments_table(&spec, black_box(&document), segments, None)
                        .map(|table| table.len())
                });
            });
            group.bench_function(BenchmarkId::new(format!("elements{which}"), name), |b| {
                b.iter(|| {
                    elements_table(&spec, black_box(&document), segments, None)
                        .map(|table| table.len())
                });
            });
        }
    }
    group.finish();
}

criterion_group! {
    name = benches;
    config = common::profiled();
    targets = process_samples, process_rows_samples, process_masked_samples, file_tables_samples
}
criterion_main!(benches);
