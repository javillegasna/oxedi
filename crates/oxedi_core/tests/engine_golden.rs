//! Event streams compared against committed golden files, each file under
//! the built-in spec of the version it declares. Small files keep
//! the full stream; the two large samples keep a count summary. Regenerate
//! with `UPDATE_GOLDEN=1 cargo test --test engine_golden`, inspect the diff,
//! commit. Goldens of other suites live in subdirectories, which this one
//! leaves alone; the 837P fixtures' goldens live in `837p/`, their openings
//! with the path of the instance they open.

mod common;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use oxedi_core::{
    engine::{Event, LoopEngine, named_lineage},
    segment::Segment,
    spec::Spec,
    tokenizer::Tokenizer,
};

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
}

fn line(spec: &Spec, event: Event, segment_id: &[u8]) -> String {
    let id = String::from_utf8_lossy(segment_id);
    match event {
        Event::LoopOpened {
            instance,
            implicit,
            segment,
        } => format!(
            "open{} {} #{segment}",
            if implicit { "!" } else { "" },
            spec.loop_name(instance.loop_id)
        ),
        Event::LoopClosed { instance } => format!("close {}", spec.loop_name(instance.loop_id)),
        Event::Captured {
            instance, segment, ..
        } => {
            format!("cap {} {id} #{segment}", spec.loop_name(instance.loop_id))
        }
        Event::Unmatched { segment, .. } => format!("unmatched {id} #{segment}"),
        Event::Empty { segment } => format!("empty #{segment}"),
    }
}

/// The id of the segment `event` names, empty for an event that names none.
fn segment_id<'a>(segments: &'a [Segment<'_>], event: Event) -> &'a [u8] {
    match event {
        Event::Captured { segment, .. }
        | Event::Unmatched { segment, .. }
        | Event::Empty { segment } => segments.get(segment).map(|s| s.id).unwrap_or(b""),
        Event::LoopOpened { .. } | Event::LoopClosed { .. } => b"",
    }
}

/// One line per engine event, in order, with the id of the segment the event
/// names.
fn lines(spec: &Spec, bytes: &[u8], delims: oxedi_core::delimiters::Delimiters) -> Vec<String> {
    let segments: Vec<_> = Tokenizer::with_delimiters(bytes, delims).collect();
    common::run_engine(spec, segments.iter().cloned())
        .into_iter()
        .map(|event| line(spec, event, segment_id(&segments, event)))
        .collect()
}

/// The lines of [`full_stream`], each opening followed by ` at ` and the path
/// of the instance it opens as a diagnostic writes it
/// (`interchange#1/group#1/transaction#1/2000A#1/2000B#1/2000C#1/2300#1`), so
/// the copies of a loop under several parents, and its instances, are told
/// apart. An ordinal counts the instances of its loop name from the start of
/// the file, across transactions and copies.
fn stream_with_paths(
    spec: &Spec,
    bytes: &[u8],
    delims: oxedi_core::delimiters::Delimiters,
) -> String {
    let segments: Vec<_> = Tokenizer::with_delimiters(bytes, delims).collect();
    let mut engine = LoopEngine::new(spec);
    let mut out = String::new();
    for step in segments.iter().map(Some).chain([None]) {
        let events = match step {
            Some(segment) => engine.feed(segment).to_vec(),
            None => engine.finish().to_vec(),
        };
        for &event in &events {
            let _ = write!(out, "{}", line(spec, event, segment_id(&segments, event)));
            if let Event::LoopOpened { .. } = event {
                let path = named_lineage(spec, &event, engine.path(), &events);
                let path: Vec<String> = (path.iter())
                    .map(|(name, ordinal)| format!("{name}#{ordinal}"))
                    .collect();
                let _ = write!(out, " at {}", path.join("/"));
            }
            out.push('\n');
        }
    }
    out
}

fn full_stream(spec: &Spec, bytes: &[u8], delims: oxedi_core::delimiters::Delimiters) -> String {
    lines(spec, bytes, delims)
        .iter()
        .fold(String::new(), |mut out, l| {
            let _ = writeln!(out, "{l}");
            out
        })
}

fn summary(spec: &Spec, bytes: &[u8], delims: oxedi_core::delimiters::Delimiters) -> String {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for key in lines(spec, bytes, delims) {
        let key = key
            .rsplit_once(" #")
            .map(|(k, _)| k.to_string())
            .unwrap_or(key);
        *counts.entry(key).or_default() += 1;
    }
    counts.into_iter().fold(String::new(), |mut out, (key, n)| {
        let _ = writeln!(out, "{key} x{n}");
        out
    })
}

#[test]
fn event_streams_match_the_golden_files() {
    let (five, four) = common::builtins();
    let mut outputs = Vec::new();
    for (name, bytes, delims) in common::all_files() {
        let spec = common::select(&five, &four, &bytes, delims);
        outputs.push(if common::SUMMARY_ONLY.contains(&name.as_str()) {
            (
                golden_dir().join(format!("{name}.summary.txt")),
                summary(spec, &bytes, delims),
            )
        } else {
            (
                golden_dir().join(format!("{name}.events.txt")),
                full_stream(spec, &bytes, delims),
            )
        });
    }
    let failures = common::compare_goldens(
        &golden_dir(),
        &outputs,
        &["project", "spec", "837p", "write"],
    );
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn event_streams_of_the_837p_fixtures_match_the_golden_files() {
    let dir = golden_dir().join("837p");
    let mut outputs: Vec<_> = (common::fixtures_837p_all().into_iter())
        .map(|(name, bytes, delims)| {
            let spec = common::builtin_837p(name, &bytes, delims);
            (
                dir.join(format!("{name}.events.txt")),
                stream_with_paths(spec, &bytes, delims),
            )
        })
        .collect();
    // A faulty fixture's diagnostics sit beside its events; the 837P suite reads them back.
    outputs.extend(
        common::fixtures_837p_faults()
            .into_iter()
            .map(|(name, bytes, delims)| {
                let spec = common::builtin_837p(name, &bytes, delims);
                (
                    dir.join(format!("{name}.diagnostics.txt")),
                    common::diagnostics_text(spec, &bytes, delims),
                )
            }),
    );
    let failures = common::compare_goldens(&dir, &outputs, &[]);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn describe_diff_reports_content_drift() {
    let actual = "line 1\nline 2a\nline 3";
    let expected = "line 1\nline 2b\nline 3";
    let diff = common::describe_diff(actual, expected);
    assert_eq!(diff, r#"line 2: actual "line 2a", expected "line 2b""#);
}

#[test]
fn describe_diff_reports_when_actual_is_longer() {
    let actual = "line 1\nline 2\nline 3 extra";
    let expected = "line 1\nline 2";
    let diff = common::describe_diff(actual, expected);
    assert_eq!(
        diff,
        r#"expected ends at line 2; actual has 1 extra line(s), first: "line 3 extra""#
    );
}

#[test]
fn describe_diff_reports_when_expected_is_longer() {
    let actual = "line 1\nline 2";
    let expected = "line 1\nline 2\nline 3 missing";
    let diff = common::describe_diff(actual, expected);
    assert_eq!(
        diff,
        r#"actual ends at line 2; expected has 1 more line(s), first: "line 3 missing""#
    );
}
