//! The table a call of `read_835` returns: its name, its columns with their
//! DuckDB types and where its rows come from.

use oxedi_core::api::{
    ColumnType, Mask, RAW_COLUMN, SegmentChoice, Spec, TableSource, TableSourceError, WholeRead,
    every_type,
};

use crate::builtins::SpecSchema;
use crate::diagnostics;
use crate::error::ReadError;
use crate::options::{Options, TableChoice};
use crate::scan::Source;
use crate::types::SqlType;

/// The table `read_835` returns and its columns, settled by the options.
pub(crate) struct Shape {
    pub(crate) table: String,
    /// The columns of a flat table; none for `*`, typed by its source.
    pub(crate) columns: Vec<(String, ColumnType)>,
    pub(crate) types: Vec<SqlType>,
    pub(super) source: Source,
}

impl Shape {
    /// The shape of the table `options` names, or of the default table of
    /// `builtin`'s spec, read for the segments the options choose.
    pub(super) fn of(builtin: &SpecSchema, options: &Options) -> Result<Shape, ReadError> {
        let name = table_name(builtin, &options.table_name)?;
        let (binary, mask) = (options.binary, options.mask.as_ref());
        Shape::named(name, options.segments, builtin.spec(), binary, mask)
    }

    /// The shape of the table `name` read with `spec` for the segments
    /// `chosen`: a table the core reads alone, with the columns it gives it,
    /// or one of the two the extension builds from a read of the whole file.
    pub(crate) fn named(
        name: &str,
        chosen: SegmentChoice,
        spec: &Spec,
        binary: bool,
        mask: Option<&Mask>,
    ) -> Result<Shape, ReadError> {
        match TableSource::of(name, chosen) {
            Ok(source) => {
                let columns = source.columns(spec, mask)?;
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
                source: Source::Every(every_type(spec)),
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
        columns: Vec<(String, ColumnType)>,
        binary: bool,
        source: Source,
    ) -> Result<Shape, ReadError> {
        let types = (columns.iter())
            .map(|(column, kind)| SqlType::of(table, column, *kind, binary))
            .collect::<Result<_, _>>()?;
        Ok(Shape {
            table: table.to_owned(),
            columns,
            types,
            source,
        })
    }
}

/// The table `table_name` names, or the default table of `builtin`'s spec.
pub(super) fn table_name<'a>(
    builtin: &'a SpecSchema,
    choice: &'a TableChoice,
) -> Result<&'a str, ReadError> {
    match choice {
        TableChoice::Named(name) => Ok(name),
        TableChoice::SpecDefault => {
            builtin
                .spec()
                .default_table()
                .ok_or_else(|| ReadError::Internal {
                    message: format!(
                        "the spec of {} declares no default table",
                        builtin.origin().describe()
                    ),
                })
        }
    }
}
