//! The tables a read gives one at a time: which there are, what each takes
//! and how its rows are built.

use super::choice::SegmentChoice;
use super::elements::{elements_columns, elements_table};
use super::file::{file_columns, file_table};
use super::read::read_tables;
use super::segments::{segments_columns, segments_table};
use crate::column::{NestedType, Table};
use crate::document::Document;
use crate::mask::Mask;
use crate::process::TableReadError;
use crate::spec::{
    NamedTablesError, ReservedTable, Spec, TableSourceError, UnknownTable, WholeRead, table_columns,
};
use crate::spec_load::Builtin;
use crate::value::ColumnType;

/// A table read alone, with what it takes. A range of segments lives only in
/// the tables with a row per segment, so no value holds one for another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableSource {
    /// The table of this name that the spec declares or derives.
    Spec(String),
    /// The `file` table: the facts about the file.
    File,
    /// The `segments` table, of the segments chosen.
    Segments(SegmentChoice),
    /// The `elements` table, of the segments chosen.
    Elements(SegmentChoice),
}

impl TableSource {
    /// The table `name` names, read for the segments `chosen`. A range of
    /// segments is refused for a table with no row per segment, and so is a
    /// reserved name whose data only a read of the whole file gives. Any
    /// name that is not reserved is a table of the spec; [`TableSource::read`]
    /// refuses one the spec has no table for.
    pub fn of(name: &str, chosen: SegmentChoice) -> Result<TableSource, TableSourceError> {
        match (ReservedTable::of(name), chosen) {
            (Some(ReservedTable::Segments), _) => Ok(TableSource::Segments(chosen)),
            (Some(ReservedTable::Elements), _) => Ok(TableSource::Elements(chosen)),
            (_, SegmentChoice::Range { .. }) => Err(TableSourceError::NoRowPerSegment {
                table: name.to_owned(),
            }),
            (Some(ReservedTable::File), _) => Ok(TableSource::File),
            (Some(ReservedTable::Diagnostics), _) => Err(WholeRead::Diagnostics.into()),
            (Some(ReservedTable::Every), _) => Err(WholeRead::Every.into()),
            (None, _) => Ok(TableSource::Spec(name.to_owned())),
        }
    }

    /// Whether the table's columns are the spec's, so that a file must be of
    /// the spec's transaction set to give its rows. A table about the file
    /// itself binds no column of a spec: a file of any transaction set gives
    /// its own rows.
    pub fn checks_transaction(&self) -> bool {
        matches!(self, TableSource::Spec(_))
    }

    /// The table's columns, name and type in order, for a read with `spec`
    /// and `mask`, known before any file is read. A table of the spec is
    /// looked up among the ones `spec` declares.
    pub fn columns(
        &self,
        spec: &Spec,
        mask: Option<&Mask>,
    ) -> Result<Vec<(String, NestedType)>, UnknownTable> {
        let about_the_file = match self {
            TableSource::Spec(name) => return Ok(table_columns(spec, spec.require_table(name)?)),
            TableSource::File => file_columns(),
            TableSource::Segments(_) => segments_columns(mask),
            TableSource::Elements(_) => elements_columns(mask),
        };
        let nested = |(name, kind): (String, ColumnType)| (name, kind.into());
        Ok(about_the_file.into_iter().map(nested).collect())
    }

    /// The table's rows for `document`, read with `spec`, which is `builtin`
    /// when it is a built-in; `mask` hides the patient data. A table of the
    /// spec holds the rows a read of the whole file gives it.
    pub fn read(
        &self,
        spec: &Spec,
        builtin: Option<&Builtin>,
        document: &Document<'_>,
        mask: Option<&Mask>,
    ) -> Result<Table, TableReadError> {
        let read = self.read_shown(spec, builtin, document, mask);
        read.map(|(table, _)| table)
    }

    /// [`TableSource::read`], with the columns of the table the mask shows
    /// on purpose (see [`Reading::shown`](super::Reading::shown)); none for
    /// a table about the file itself.
    pub fn read_shown(
        &self,
        spec: &Spec,
        builtin: Option<&Builtin>,
        document: &Document<'_>,
        mask: Option<&Mask>,
    ) -> Result<(Table, Vec<String>), TableReadError> {
        let alone = |table: Table| (table, Vec::new());
        match self {
            TableSource::Spec(name) => spec_table(spec, document, name, mask).map_err(Into::into),
            TableSource::File => file_table(builtin, document).map(alone).map_err(Into::into),
            TableSource::Segments(chosen) => (segments_table(spec, document, *chosen, mask))
                .map(alone)
                .map_err(Into::into),
            TableSource::Elements(chosen) => (elements_table(spec, document, *chosen, mask))
                .map(alone)
                .map_err(Into::into),
        }
    }
}

/// The table `name` of `spec`, filled alone from `document`, with the
/// columns the mask shows on purpose.
fn spec_table(
    spec: &Spec,
    document: &Document<'_>,
    name: &str,
    mask: Option<&Mask>,
) -> Result<(Table, Vec<String>), NamedTablesError> {
    let (mut tables, shown) = read_tables(document, spec, &[name], mask)?;
    let table = tables.remove(name).ok_or_else(|| {
        let tables = tables.iter().map(|table| table.name().to_owned()).collect();
        let name = name.to_owned();
        NamedTablesError::Unknown(UnknownTable { name, tables })
    })?;
    Ok((table, shown))
}
