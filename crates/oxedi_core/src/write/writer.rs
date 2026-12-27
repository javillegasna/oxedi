//! The entry points: tables and an envelope in, the file's bytes out.
//!
//! Writing deduces the set of tables given, compiles its write plan, binds
//! the caller's tables to the spec's, nests the rows by their references,
//! walks the loops and then reads the written file back with the spec: every
//! diagnostic of that read is a finding, named by the cell, row or envelope
//! field behind it. The read is skipped when a value holds a delimiter,
//! because the file then splits where the data does not.

use crate::column::Tables;
use crate::delimiters::version_carries_repetition;
use crate::diagnostic::{Diagnostic, Rule};
use crate::document::Document;
use crate::process::Processor;
use crate::spec::Spec;

use super::data::bind;
use super::emit::Emitter;
use super::envelope::{Envelope, delimiters, for_spec, interchange_version};
use super::finding::{Finding, ValueOrigin, WriteError};
use super::hierarchy::OpenLevels;
use super::layout::Layout;
use super::nest::nest;
use super::plan::WritePlan;
use super::trace::Traces;
use super::written::WrittenTables;

/// Writes `tables` as one interchange of `spec`, or returns every finding
/// that keeps them from making a valid file, and nothing else.
///
/// `tables` hold the spec's declared tables by name, or its automatic ones,
/// with the columns and types a parse with the spec gives; a table left out
/// has no rows and a column left out is null. The names say which of the two
/// sets is written, a mix is refused, and `parties` and `party_ids` are
/// ignored.
///
/// The headers come from `envelope`; the automatic tables of the envelope
/// loops give how many there are and their other segments.
///
/// A null cell writes nothing, so its element is left out at the end of a
/// segment; in the middle of a segment it is written as an empty element,
/// which a parse reads back as empty text, not null. Only trailing nulls
/// read back as null.
///
/// The null id, parent pointer and child code of a hierarchical level are
/// the exception: they are written with the values the nesting gives them.
pub fn write(spec: &Spec, tables: &Tables, envelope: &Envelope) -> Result<Vec<u8>, WriteError> {
    let (bytes, findings) = write_with_findings(spec, tables, envelope)?;
    if findings.is_empty() {
        Ok(bytes)
    } else {
        Err(WriteError::Findings(findings))
    }
}

/// Writes `tables` as [`write()`] does, but returns the bytes together with
/// the findings instead of refusing them. Errors that leave nothing to
/// write (a spec that cannot be written, tables or delimiters that do not
/// fit) are still returned.
///
/// When a value holds a delimiter the written file splits where the data
/// does not, so it is not read back: the findings then list what the
/// writer itself found, without those of reading the file.
pub fn write_with_findings(
    spec: &Spec,
    tables: &Tables,
    envelope: &Envelope,
) -> Result<(Vec<u8>, Vec<Finding>), WriteError> {
    let written = WrittenTables::of(spec, tables)?;
    let plan = WritePlan::of(written)?;
    // A given edges table is checked and fills the empty ancestor columns:
    // rows are placed by their ancestor columns.
    let (data, _lineage) = bind(written, tables)?;
    let version = interchange_version(spec, envelope);
    let carries = version_carries_repetition(&version);
    let effective = for_spec(envelope, carries);
    let envelope = &*effective;
    let delimiters = delimiters(envelope, carries.then_some(version.as_slice()))?;
    let mut findings = Vec::new();
    written.check_envelopes(&data, &mut findings)?;
    let nest = nest(written, &plan, &data, &mut findings);
    let layout = Layout::new(written, &plan);
    let mut emitter = Emitter {
        spec,
        tables: written,
        plan: &plan,
        layout: &layout,
        data: &data,
        nest: &nest,
        envelope,
        syntax: envelope.delimiters.syntax(),
        delimiters,
        out: Vec::new(),
        traces: Traces::default(),
        findings: Vec::new(),
        last: vec![None; written.all().len()],
        counters: vec![envelope.control_number; spec.loops().len()],
        levels: OpenLevels::default(),
        parts: Vec::new(),
        texts: Vec::new(),
    };
    emitter.run();
    let Emitter {
        out,
        traces,
        findings: found,
        ..
    } = emitter;
    findings.extend(found);
    read_back(
        written,
        &out,
        envelope.delimiters.release,
        &traces,
        &mut findings,
    )?;
    Ok((out, findings))
}

/// Reads the written file back and reports its diagnostics, unless a value
/// holds a delimiter: the file then splits where the data does not.
fn read_back(
    written: WrittenTables<'_>,
    bytes: &[u8],
    release: Option<u8>,
    traces: &Traces,
    findings: &mut Vec<Finding>,
) -> Result<(), WriteError> {
    let splits = |finding: &Finding| matches!(finding, Finding::DelimiterInValue { .. });
    if findings.iter().any(splits) {
        return Ok(());
    }
    let document = match Document::parse_with_release(bytes, release) {
        Ok(document) => document,
        Err(_) if !findings.is_empty() => return Ok(()),
        Err(error) => return Err(WriteError::Unreadable(error)),
    };
    let (_, diagnostics) = Processor::run(written.spec, &document, None);
    let names = |table: usize, column: Option<usize>| match column {
        None => written.name(table),
        Some(column) => written.column_name(table, column),
    };
    for diagnostic in diagnostics {
        let origin = origin_of(&diagnostic, traces, &names);
        findings.push(Finding::ReadBack {
            origin,
            diagnostic: Box::new(diagnostic),
        });
    }
    Ok(())
}

/// The cell, row or envelope field behind a diagnostic about the written
/// file. A rule about a whole instance, reported where it closes, names the
/// row that opened it; a control number mismatch names the closer's
/// element, which the envelope wrote.
pub(super) fn origin_of(
    diagnostic: &Diagnostic,
    traces: &Traces,
    names: &dyn Fn(usize, Option<usize>) -> String,
) -> Option<ValueOrigin> {
    let opened = match &diagnostic.rule {
        Rule::RequiredOccurrenceMissing { opened_at, .. }
        | Rule::RequiredLoopMissing { opened_at, .. }
        | Rule::UnterminatedLoop { opened_at, .. } => Some(*opened_at),
        _ => None,
    };
    match opened {
        Some(opened_at) => opened_at.and_then(|segment| traces.origin(segment, None, None, names)),
        None => diagnostic.segment.and_then(|segment| {
            traces.origin(segment, diagnostic.element, diagnostic.component, names)
        }),
    }
}
