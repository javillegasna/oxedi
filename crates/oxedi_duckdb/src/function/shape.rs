//! The table a call of `read_x12` returns: its name, its columns with their
//! DuckDB types and where its rows come from.

use oxedi_core::api::{
    Mask, NestedType, RAW_COLUMN, SegmentChoice, TableSource, TableSourceError, WholeRead,
    default_table,
};

use crate::builtins::SpecSchema;
use crate::diagnostics;
use crate::error::ReadError;
use crate::options::{Options, TableChoice};
use crate::scan::Source;
use crate::types::SqlType;

/// The table `read_x12` returns and its columns, settled by the options.
pub(crate) struct Shape {
    pub(crate) table: String,
    /// The columns of a flat table; none for `*`, typed by its source.
    pub(crate) columns: Vec<(String, NestedType)>,
    pub(crate) types: Vec<SqlType>,
    pub(super) source: Source,
}

impl Shape {
    /// The shape of the table `options` names, or of the default table of
    /// `builtin`'s spec, read for the segments the options choose under
    /// `mask`, the options' mask over that spec.
    pub(super) fn of(
        builtin: &SpecSchema,
        options: &Options,
        mask: Option<&Mask>,
    ) -> Result<Shape, ReadError> {
        let name = table_name(builtin, &options.table_name)?;
        Shape::named(name, options.segments, builtin, options.binary, mask)
    }

    /// The shape of the table `name` read with `schema`'s spec for the
    /// segments `chosen`: a table the core reads alone, with the columns it
    /// gives it, or one of the two the extension builds from a read of the
    /// whole file.
    pub(crate) fn named(
        name: &str,
        chosen: SegmentChoice,
        schema: &SpecSchema,
        binary: bool,
        mask: Option<&Mask>,
    ) -> Result<Shape, ReadError> {
        match TableSource::of(name, chosen) {
            Ok(source) => {
                let columns = columns_of(&source, schema, mask)?;
                Shape::typed(name, columns, binary, Source::Table(source)).map(Shape::with_blob_raw)
            }
            Err(TableSourceError::NoRowPerSegment { table }) => {
                Err(ReadError::SegmentRangeTable { table })
            }
            Err(TableSourceError::WholeRead(WholeRead::Diagnostics)) => Ok(Shape {
                table: name.to_owned(),
                columns: diagnostics::columns(),
                types: diagnostics::types(binary)?,
                source: Source::Diagnostics,
            }),
            Err(TableSourceError::WholeRead(WholeRead::Every)) => Ok(Shape {
                table: name.to_owned(),
                columns: Vec::new(),
                types: Vec::new(),
                source: Source::Every(schema.every_type()),
            }),
        }
    }

    /// The shape with the `raw` column of the `segments` table a `BLOB`
    /// whatever `binary` says: the bytes of a piece are not text.
    fn with_blob_raw(mut self) -> Shape {
        if !matches!(self.source, Source::Table(TableSource::Segments(_))) {
            return self;
        }
        let raw = self.columns.iter().position(|(name, _)| name == RAW_COLUMN);
        if let Some(slot) = raw.and_then(|at| self.types.get_mut(at)) {
            *slot = SqlType::Blob;
        }
        self
    }

    /// The shape of the table `table` with `columns`, each given its DuckDB
    /// type.
    fn typed(
        table: &str,
        columns: Vec<(String, NestedType)>,
        binary: bool,
        source: Source,
    ) -> Result<Shape, ReadError> {
        let types = (columns.iter())
            .map(|(column, kind)| SqlType::of(table, column, kind, binary))
            .collect::<Result<_, _>>()?;
        Ok(Shape {
            table: table.to_owned(),
            columns,
            types,
            source,
        })
    }
}

/// The columns `source` reads: the schema's for a table of the spec, the
/// core's for a table about the file itself.
fn columns_of(
    source: &TableSource,
    schema: &SpecSchema,
    mask: Option<&Mask>,
) -> Result<Vec<(String, NestedType)>, ReadError> {
    match source {
        TableSource::Spec(name) => Ok(schema.require_table(name)?.columns.clone()),
        about_the_file => Ok(about_the_file.columns(schema.spec(), mask)?),
    }
}

/// The table `table_name` names, or the default table of `builtin`'s spec
/// when the schema projects it.
pub(super) fn table_name<'a>(
    builtin: &'a SpecSchema,
    choice: &'a TableChoice,
) -> Result<&'a str, ReadError> {
    match choice {
        TableChoice::Named(name) => Ok(name),
        TableChoice::SpecDefault => default_table(builtin.spec())
            .filter(|name| builtin.table(name).is_some())
            .ok_or_else(|| ReadError::NoDefaultTable {
                tables: (builtin.tables.iter().map(|table| table.name.clone())).collect(),
            }),
    }
}
