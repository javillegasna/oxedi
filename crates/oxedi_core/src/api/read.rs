//! The reads over a whole file.

use std::borrow::Cow;
use std::ops::Deref;
use std::sync::Arc;

use super::batches::innermost_envelope;
use super::choice::{ChosenSpec, DelimiterChoice, SpecChoice};
use crate::column::Tables;
use crate::diagnostic::Diagnostic;
use crate::document::{Document, DocumentError};
use crate::element::Element;
use crate::mask::Mask;
use crate::process::{Processor, ReadingError};
use crate::segment::Segment;
use crate::spec::{DeclaredVersion, NamedTablesError, OtherTransaction, Spec, TableSet};
use crate::spec_load::derivation;
use crate::tree::LoopTree;

/// What a read takes besides the bytes.
#[derive(Debug, Clone)]
pub struct ReadOptions<'m, G = Arc<Spec>> {
    /// Which spec the file is read with.
    pub spec: SpecChoice<G>,
    /// Where the delimiters come from.
    pub delimiters: DelimiterChoice,
    /// The mask applied to the tables and the diagnostics; `None` is no mask.
    pub mask: Option<&'m Mask>,
}

impl<G> Default for ReadOptions<'_, G> {
    fn default() -> Self {
        Self {
            spec: SpecChoice::Declared,
            delimiters: DelimiterChoice::FromHeader,
            mask: None,
        }
    }
}

/// What a read gives.
#[derive(Debug)]
pub struct Reading<'a, G = Arc<Spec>> {
    /// The indexed file.
    pub document: Document<'a>,
    /// The spec it was read with.
    pub spec: ChosenSpec<G>,
    /// The tables of the set read, filled: the declared ones and `edges`,
    /// or with [`read_with`] and [`TableSet::All`] the automatic ones too.
    pub tables: Tables,
    /// Every diagnostic, in stream order.
    pub diagnostics: Vec<Diagnostic>,
}

/// Indexes `bytes`, chooses the spec and reads the file with it: the
/// declared tables, `edges` and the diagnostics of [`Processor::run`]. It
/// derives nothing; [`read_with`] reads another set.
pub fn read<'a, G: Deref<Target = Spec>>(
    bytes: impl Into<Cow<'a, [u8]>>,
    options: ReadOptions<'_, G>,
) -> Result<Reading<'a, G>, DocumentError> {
    let document = options.delimiters.document(bytes)?;
    let spec = options.spec.choose(document.segments());
    let (tables, diagnostics) = Processor::run(spec.spec(), &document, options.mask);
    Ok(Reading {
        document,
        spec,
        tables,
        diagnostics,
    })
}

/// [`read`], filling the tables of `set`: the diagnostics of
/// [`Processor::run_with`]. Bytes that cannot be indexed, and automatic
/// tables the spec cannot derive, are a [`ReadingError`].
pub fn read_with<'a, G: Deref<Target = Spec>>(
    bytes: impl Into<Cow<'a, [u8]>>,
    options: ReadOptions<'_, G>,
    set: TableSet,
) -> Result<Reading<'a, G>, ReadingError> {
    let document = (options.delimiters.document(bytes)).map_err(ReadingError::Document)?;
    let spec = options.spec.choose(document.segments());
    let run = Processor::run_with(spec.spec(), &document, options.mask, set, derivation());
    let (tables, diagnostics) = run.map_err(ReadingError::Automatic)?;
    Ok(Reading {
        document,
        spec,
        tables,
        diagnostics,
    })
}

/// Refuses `document` as another transaction set or guide than `spec` reads
/// when both of the file's marks disagree with the spec: it does not declare
/// a version the spec covers (the first segment the declaration names, as
/// the choice of a spec reads it), and a transaction header (the trigger of
/// the innermost envelope loop) holds, at an element `spec` restricts to
/// codes, a non-empty code outside them. A file that declares the spec's
/// version is read, a wrong header code then being an element diagnostic; a
/// spec that declares no version, or restricts no element of its header,
/// refuses nothing. Only the declaration and the headers are parsed.
pub fn check_transaction(spec: &Spec, document: &Document<'_>) -> Result<(), OtherTransaction> {
    let Some(version) = spec.version() else {
        return Ok(());
    };
    let declared = (0..document.len())
        .find(|&index| document.segment_id(index) == Some(version.segment.as_slice()))
        .and_then(|index| document.segment(index))
        .and_then(|segment| version.matches(&segment));
    let Some(header) = innermost_envelope(spec).map(|id| spec.get(id).trigger.segment.as_slice())
    else {
        return Ok(());
    };
    let coded: Vec<(usize, &[String])> = spec.segment(header).map_or(Vec::new(), |def| {
        let coded = def.elements.iter().filter(|(_, def)| !def.codes.is_empty());
        coded.map(|(&at, def)| (at, def.codes.as_slice())).collect()
    });
    if declared == Some(true) || coded.is_empty() {
        return Ok(());
    }
    let refusal = (0..document.len())
        .filter(|&index| document.segment_id(index) == Some(header))
        .filter_map(|index| document.segment(index))
        .find_map(|segment| refusal(&segment, &coded, version));
    refusal.map_or(Ok(()), Err)
}

// The first element of the header `segment` that holds a code outside the
// spec's; an empty or absent element is left to the element checks.
fn refusal(
    segment: &Segment<'_>,
    coded: &[(usize, &[String])],
    version: &DeclaredVersion,
) -> Option<OtherTransaction> {
    coded.iter().find_map(|&(position, codes)| {
        let Some(Element::Simple(value)) = segment.element(position) else {
            return None;
        };
        let value: &[u8] = value.as_ref();
        let known = codes.iter().any(|code| code.as_bytes() == value);
        (!value.is_empty() && !known).then(|| OtherTransaction {
            segment: segment.index,
            at: format!("{}{position:02}", String::from_utf8_lossy(segment.id)),
            found: String::from_utf8_lossy(value).into_owned(),
            codes: codes.into(),
            version_at: format!(
                "{}{:02}",
                String::from_utf8_lossy(&version.segment),
                version.element
            ),
            versions: version
                .values
                .iter()
                .map(|value| String::from_utf8_lossy(value).into_owned())
                .collect(),
        })
    })
}

/// Reads an indexed `document` with a `spec` already chosen, filling only the
/// tables named in `names`, declared or automatic, and collecting no
/// diagnostics. A name no table has, or an automatic table the spec cannot
/// derive, is a [`NamedTablesError`].
pub fn read_tables(
    document: &Document<'_>,
    spec: &Spec,
    names: &[&str],
    mask: Option<&Mask>,
) -> Result<Tables, NamedTablesError> {
    Processor::run_tables(spec, document, names, mask, derivation())
}

/// [`read`], and the loop tree of the file. The tables and diagnostics are
/// those of [`read`]: it derives nothing; [`read_tree_with`] reads another
/// set.
pub fn read_tree<'a, G: Deref<Target = Spec>>(
    bytes: impl Into<Cow<'a, [u8]>>,
    options: ReadOptions<'_, G>,
) -> Result<(Reading<'a, G>, LoopTree), DocumentError> {
    let document = options.delimiters.document(bytes)?;
    let spec = options.spec.choose(document.segments());
    let processor = Processor::new(spec.spec(), document.delimiters());
    let (tables, diagnostics, tree) = fold_tree(processor.with_mask(options.mask), &document);
    let reading = Reading {
        document,
        spec,
        tables,
        diagnostics,
    };
    Ok((reading, tree))
}

/// [`read_with`], and the loop tree of the file. The tables, the diagnostics
/// and the errors are those of [`read_with`].
pub fn read_tree_with<'a, G: Deref<Target = Spec>>(
    bytes: impl Into<Cow<'a, [u8]>>,
    options: ReadOptions<'_, G>,
    set: TableSet,
) -> Result<(Reading<'a, G>, LoopTree), ReadingError> {
    let document = (options.delimiters.document(bytes)).map_err(ReadingError::Document)?;
    let spec = options.spec.choose(document.segments());
    let processor = (Processor::with_set(spec.spec(), document.delimiters(), set, derivation()))
        .map_err(ReadingError::Automatic)?;
    let (tables, diagnostics, tree) = fold_tree(processor.with_mask(options.mask), &document);
    let reading = Reading {
        document,
        spec,
        tables,
        diagnostics,
    };
    Ok((reading, tree))
}

/// One pass: every segment goes to the processor and its events to the tree.
fn fold_tree(
    mut processor: Processor<'_>,
    document: &Document<'_>,
) -> (Tables, Vec<Diagnostic>, LoopTree) {
    let mut builder = LoopTree::builder();
    let mut diagnostics = Vec::new();
    // One segment buffer for the whole pass, as `Processor::run` keeps.
    let mut segment = Segment::empty();
    let mut index = 0;
    while document.segment_into(index, &mut segment) {
        let output = processor.feed(&segment);
        builder.on(output.events());
        diagnostics.extend_from_slice(output.diagnostics());
        index += 1;
    }
    let output = processor.finish();
    builder.on(output.events());
    diagnostics.extend_from_slice(output.diagnostics());
    (processor.take_tables(), diagnostics, builder.finish())
}
