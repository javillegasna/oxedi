//! The reads over a whole file.

use std::borrow::Cow;
use std::ops::Deref;
use std::sync::Arc;

use super::choice::{ChosenSpec, DelimiterChoice, SpecChoice};
use crate::column::Tables;
use crate::diagnostic::Diagnostic;
use crate::document::{Document, DocumentError};
use crate::mask::Mask;
use crate::process::{Processor, ReadingError};
use crate::spec::{NamedTablesError, Spec, TableSet};
use crate::spec_load::derivation;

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
    /// The columns the mask shows on purpose (see
    /// [`Processor::shown`]); empty without a mask.
    pub shown: Vec<String>,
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
    let processor = Processor::new(spec.spec(), document.delimiters()).with_mask(options.mask);
    let shown = processor.shown().to_vec();
    let (tables, diagnostics) = processor.run_document(&document);
    Ok(Reading {
        document,
        spec,
        tables,
        diagnostics,
        shown,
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
    let processor = Processor::with_set(spec.spec(), document.delimiters(), set, derivation())
        .map_err(ReadingError::Automatic)?
        .with_mask(options.mask);
    let shown = processor.shown().to_vec();
    let (tables, diagnostics) = processor.run_document(&document);
    Ok(Reading {
        document,
        spec,
        tables,
        diagnostics,
        shown,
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
    read_tables_shown(document, spec, names, mask).map(|(tables, _)| tables)
}

/// [`read_tables`], with the columns of those tables the mask shows on
/// purpose (see [`Reading::shown`]).
pub fn read_tables_shown(
    document: &Document<'_>,
    spec: &Spec,
    names: &[&str],
    mask: Option<&Mask>,
) -> Result<(Tables, Vec<String>), NamedTablesError> {
    let processor = Processor::with_tables(spec, document.delimiters(), names, derivation())?;
    let processor = processor.with_mask(mask);
    let shown = processor.shown().to_vec();
    Ok((processor.run_document_tables(document), shown))
}
